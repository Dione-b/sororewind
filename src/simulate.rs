//! simulate: diagnose a transaction the RPC refuses before it is sent.
//!
//! A call refused in simulation has no hash, no footprint and no recorded
//! result, so there is nothing to replay or to compare. The RPC's
//! `simulateTransaction` still returns the host's diagnostic events; this
//! turns them into the same diagnostic a replay gets, and says plainly that
//! nothing was compared with the network. The transaction is never submitted.

use std::path::PathBuf;

use serde::Serialize;
use stellar_xdr::{DiagnosticEvent, ScError, TransactionEnvelope};

use crate::codec;
use crate::diagnostic::{self, Diagnostic};
use crate::display;
use crate::error::{Result, RewindError};
use crate::network::Network;
use crate::pipeline;
use crate::progress::{Progress, Step};
use crate::report::SCHEMA_VERSION;
use crate::rpc::RpcClient;
use crate::story::{self, Story};

/// What to simulate.
#[derive(Debug, Clone)]
pub struct Request {
    /// The unsent transaction: a `TransactionEnvelope` in base64 XDR.
    pub envelope: String,
    /// The network the caller believes the RPC serves.
    pub network: Option<Network>,
    /// Read the failing contract's error names from this WASM instead of the
    /// ledger.
    pub wasm_debug: Option<PathBuf>,
}

/// A failure the RPC reported while simulating.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Simulation {
    /// Version of this JSON document, shared with the replay report.
    pub schema_version: u32,
    /// Always `simulation_failed`.
    pub status: &'static str,
    /// Network name, or its passphrase for a custom network.
    pub network: String,
    /// The RPC that ran the simulation.
    pub rpc: String,
    /// The latest ledger the RPC knew, whose state it used.
    pub ledger: u32,
    /// The failure, as in a replay report.
    pub diagnostic: Diagnostic,
    /// Always `not_compared`: the network recorded no result.
    pub replay: NotCompared,
    /// The failure and the call tree.
    #[serde(flatten)]
    pub story: Story,
    /// The host's diagnostic events, as the RPC returned them.
    pub diagnostics: Events,
}

/// The verdict of a simulation, where a replay has one.
#[derive(Debug, Clone, Serialize)]
pub struct NotCompared {
    /// Always `not_compared`.
    pub status: &'static str,
}

/// The diagnostic events of a simulation.
#[derive(Debug, Clone, Serialize)]
pub struct Events {
    /// Each event in a line.
    pub simulation: Vec<String>,
    /// Each event whole, in base64 XDR.
    #[serde(rename = "simulationXdr")]
    pub simulation_xdr: Vec<String>,
}

/// Simulate `request.envelope` on `rpc` and diagnose the failure. A
/// simulation that succeeds, or that the RPC refuses before reaching the
/// host, is an error: there is no host failure to explain.
pub async fn run(
    rpc: &RpcClient,
    request: &Request,
    progress: &dyn Progress,
) -> Result<Simulation> {
    // Only to refuse something else than an envelope before any request; the
    // RPC gets the caller's own bytes.
    codec::decode::<TransactionEnvelope>(&request.envelope, "the envelope").map_err(|_| {
        RewindError::InvalidOption {
            name: "--envelope",
            reason: "not a TransactionEnvelope in base64 XDR".into(),
        }
    })?;
    progress.step(Step::Simulating);
    let (network, response) = tokio::try_join!(
        pipeline::checked_network(rpc, request.network),
        rpc.simulate_transaction(&request.envelope),
    )?;
    let Some(reason) = response.error else {
        return Err(RewindError::SimulationSucceeded);
    };
    let events: Vec<DiagnosticEvent> = response
        .events
        .iter()
        .map(|event| codec::decode(event, "simulateTransaction events"))
        .collect::<Result<_>>()?;
    let Some(fatal) = fatal_error(&events, &reason) else {
        return Err(RewindError::SimulationRefused { reason });
    };
    let mut story = Story::build(&events, Some(&fatal));
    pipeline::name_errors(rpc, request.wasm_debug.as_deref(), None, &mut story).await?;
    let failure = story
        .failure
        .as_ref()
        .ok_or(RewindError::SimulationRefused { reason })?;
    Ok(Simulation {
        schema_version: SCHEMA_VERSION,
        status: "simulation_failed",
        network: network.label(),
        rpc: rpc.origin(),
        ledger: response.latest_ledger,
        diagnostic: diagnostic::simulated(failure),
        replay: NotCompared {
            status: "not_compared",
        },
        diagnostics: Events {
            simulation: events.iter().map(display::diagnostic).collect(),
            simulation_xdr: response.events,
        },
        story,
    })
}

/// The error the simulation ended in. The RPC gives it as text (`HostError:
/// Error(Contract, #11)`), and the events hold it whole: the last one the text
/// names, since an earlier error may have been caught by a `try_call`.
fn fatal_error(events: &[DiagnosticEvent], reason: &str) -> Option<ScError> {
    story::errors(events)
        .into_iter()
        .rev()
        .find(|error| reason.starts_with(&format!("HostError: {}", host_text(error))))
}

/// An error the way the host prints it.
fn host_text(error: &ScError) -> String {
    let code = match error {
        ScError::Contract(code) => format!("#{code}"),
        other => {
            display::error_code(other).map_or_else(String::new, |code| code.name().to_string())
        }
    };
    format!("Error({}, {code})", error.name())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::b64_encode;
    use crate::progress::Silent;
    use crate::test_support::{InvokeSpec, MemoryTransport, error_event, fn_call, invoke_envelope};
    use serde_json::{Value, json};
    use stellar_xdr::ScErrorCode;

    const OUTER: [u8; 32] = [1; 32];
    const INNER: [u8; 32] = [2; 32];

    fn xdr<T: stellar_xdr::WriteXdr>(value: &T) -> String {
        b64_encode(&codec::encode(value, "a test value").unwrap())
    }

    async fn simulate(result: Value) -> Result<Simulation> {
        let transport = MemoryTransport::new()
            .on(
                "getNetwork",
                &json!({ "result": { "passphrase": Network::Testnet.passphrase() } }),
            )
            .on("simulateTransaction", &json!({ "result": result }))
            // The error's contract is not on the ledger: it stays a number.
            .on(
                "getLedgerEntries",
                &json!({ "result": { "entries": [], "latestLedger": 7 } }),
            );
        let request = Request {
            envelope: xdr(&invoke_envelope(&InvokeSpec::default())),
            network: None,
            wasm_debug: None,
        };
        run(&RpcClient::new(transport), &request, &Silent).await
    }

    fn refused(error: &str, events: &[DiagnosticEvent]) -> Value {
        let events: Vec<_> = events.iter().map(xdr).collect();
        json!({ "error": error, "events": events, "latestLedger": 7 })
    }

    #[tokio::test]
    async fn a_refused_call_is_diagnosed_without_claiming_a_match() {
        let events = [
            fn_call(None, OUTER, "submit", vec![]),
            fn_call(Some(OUTER), INNER, "transfer", vec![]),
            error_event(
                Some(INNER),
                ScError::Contract(11),
                "balance is deauthorized",
            ),
            error_event(Some(OUTER), ScError::Contract(11), "escalating error"),
        ];
        let error = "HostError: Error(Contract, #11)\n\nEvent log (newest first):";
        let simulation = simulate(refused(error, &events)).await.unwrap();

        let document = serde_json::to_value(&simulation).unwrap();
        assert_eq!(document["status"], "simulation_failed");
        assert_eq!(document["replay"]["status"], "not_compared");
        assert_eq!(document["ledger"], 7);
        let diagnostic = &document["diagnostic"];
        assert_eq!(diagnostic["code"], "SRW1004");
        assert_eq!(diagnostic["location"]["function"], "transfer");
        assert_eq!(diagnostic["details"]["contractCode"], 11);
        assert_eq!(diagnostic["evidence"]["source"], "rpc_simulation");
        assert_eq!(diagnostic["evidence"]["outcomeReproduced"], false);

        let text = crate::render::simulation(&simulation, false, crate::render::Detail::Compact);
        assert!(text.contains("not compared with the network"), "{text}");
        assert!(!text.contains("reproduced"), "{text}");
    }

    #[test]
    fn the_fatal_error_is_the_one_the_rpc_names() {
        let caught = ScError::Contract(1);
        let fatal = ScError::Storage(ScErrorCode::MissingValue);
        let events = [
            error_event(Some(OUTER), fatal.clone(), "missing"),
            error_event(Some(INNER), caught, "caught by a try_call"),
        ];
        let named = |reason| fatal_error(&events, reason);
        assert_eq!(
            named("HostError: Error(Storage, MissingValue)"),
            Some(fatal)
        );
        assert_eq!(named("HostError: Error(Contract, #12)"), None);
        assert_eq!(named("transaction contains no operation"), None);
    }

    #[tokio::test]
    async fn nothing_to_explain_is_an_error() {
        let succeeded = simulate(json!({ "latestLedger": 7, "events": [] })).await;
        assert_eq!(succeeded.unwrap_err().kind(), "simulation_succeeded");

        let refused = simulate(refused("unsupported operation type", &[])).await;
        let error = refused.unwrap_err();
        assert_eq!(error.kind(), "simulation_refused");
        assert!(error.to_string().contains("unsupported operation type"));
    }

    #[tokio::test]
    async fn an_invalid_envelope_is_refused_before_any_request() {
        let transport = MemoryTransport::new();
        let calls = transport.calls();
        let request = Request {
            envelope: "AAAA".into(),
            network: None,
            wasm_debug: None,
        };
        let error = run(&RpcClient::new(transport), &request, &Silent)
            .await
            .unwrap_err();
        assert_eq!(error.kind(), "invalid_option");
        assert!(calls.lock().unwrap().is_empty());
    }
}

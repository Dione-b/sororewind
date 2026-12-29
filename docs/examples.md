# Offline replay examples

Run these commands from the repository root with `sororewind` on your PATH.
Each fixture contains the recorded RPC responses, original transaction hash
and network information needed for the replay. The commands work without
network access.

Each example shows the default output, a compiler-style diagnostic, and the
full narrative `--trace` prints, both captured by the narrative tests. The
exit status is shown separately because the CLI reports it to the shell.

## contract-error

A token transfer fails with `BalanceError` because the resulting balance would be negative.

Original network `testnet` and transaction `dd1f9bb61fc8d599aa7914469f4e013b40648a6dcd1adb6d294467f55efa53db`.

```bash
sororewind --fixture fixtures/contract-error
```

Expected output (exit status `0`).

```text
error[SRW1004]: Contract returned an error
 --> CDLZF…GCYSC::transfer()

  error    BalanceError (#10)
  message  resulting balance is not within the allowed range [10000000, -15000000100, 9223372036854775807]
  cause    The transfer would put an account balance outside the token's permitted range.
  help     Compare the attempted amount with the available balance and any account limits.

✓ replay: trap reproduced · testnet / ledger 5672381
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/contract-error --trace
```

```text
sororewind  dd1f9b…53db  testnet
ledger 5672381 · protocol 30 · 2026-11-11 08:25:48 UTC

findings
  error      the transaction failed: contract error #10 (BalanceError) in transfer
             The transfer would put an account balance outside the token's permitted range.
             check (not verified): Compare the attempted amount with the available balance and any account limits.

✓ replay matches network
  on-chain  trapped
  local     trapped

where it broke
  contract error #10 · BalanceError
  "resulting balance is not within the allowed range [10000000, -15000000100, 9223372036854775807]"
  in CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC::transfer (depth 0)

call tree
CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC::transfer(GB2YUAICRUQNAHAEAYDA7SS4SGQTECKKCU6PQ7BX32ZRX67VBH7MSCWC, GBZH7YHAQYRG3MQFKFZDOGIKEEYGZ6LJNCEHYOA7K7BDLJGLQI6R3RAG, 20000000000)  ✗
```

## nested-contract-error

A nested contract call fails with the contract-defined error `Limit`. The call tree and failure depth identify where it was raised.

Original network `testnet` and transaction `4420c14ada7c0414e83a018af29d3605a0e1c7317f01c92629ba8874b2a903a0`.

```bash
sororewind --fixture fixtures/nested-contract-error
```

Expected output (exit status `0`).

```text
error[SRW1004]: Contract returned an error
 --> CCUHQ…OC6VO::execute()

  error  Limit (#17)
  cause  The contract returned an application-defined error.
  help   Check the named error in the contract spec and the innermost failing call's inputs.

✓ replay: trap reproduced · testnet / ledger 5678938
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/nested-contract-error --trace
```

```text
sororewind  4420c1…03a0  testnet
ledger 5678938 · protocol 30 · 2026-11-11 17:32:13 UTC

findings
  error      the transaction failed: contract error #17 (Limit) in execute
             The contract returned an application-defined error.
             check (not verified): Check the named error in the contract spec and the innermost failing call's inputs.

✓ replay matches network
  on-chain  trapped
  local     trapped

where it broke
  contract error #17 · Limit
  "failing with contract error [17]"
  in CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO::execute (depth 0)

call tree
CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO::execute({actions: [[Supply, CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU, 300000000]], deadline: 1794418443, epoch: 1794412778, nonce: 1, target: 0xddf6020d009b0ffe…(32 bytes), version: 1})  ✗
    · VM call trapped with HostError [execute, contract error #17]
├─ CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU::balance(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCOF6WEYQQUFIMR4SEVELW4AGZAOYMGZCYCQVXN7AFGWZXXVEDPXQ5K7::balance(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC::balance(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_positions(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_reserve(CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_reserve_emissions(7)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_reserve_emissions(6)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_user_emissions(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO, 6)
├─ CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU::balance(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_positions(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_reserve(CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::submit(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO, CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO, CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO, [{address: CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU, amount: 300000000, request_type: 0}])
│  └─ CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU::transfer(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO, CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF, 300000000)
├─ CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU::balance(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_positions(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU::balance(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCOF6WEYQQUFIMR4SEVELW4AGZAOYMGZCYCQVXN7AFGWZXXVEDPXQ5K7::balance(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC::balance(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_positions(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_reserve(CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_reserve_emissions(7)
├─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_reserve_emissions(6)
└─ CCEBVDYM32YNYCVNRXQKDFFPISJJCV557CDZEIRBEE4NCV4KHPQ44HGF::get_user_emissions(CCUHQJ3FSGC26UOCLN3EK2DUO725ZLBVRUF5B7N36W6MB3DM4JEOC6VO, 6)
```

## auth-error

A token transfer fails because the invocation does not satisfy the required authorization.

Original network `testnet` and transaction `b5f65dde0461c2975ed47a1b6f8f270c0de5a5918daaa2fa4d8c4e44670c00a0`.

```bash
sororewind --fixture fixtures/auth-error
```

Expected output (exit status `0`).

```text
error[SRW1002]: Authorization failed
 --> CDLZF…GCYSC::transfer()

  rejected  InsufficientSignatures (#3) in __check_auth
  host      auth/InvalidAction
  cause     A custom account rejected authorization and the host surfaced its contract error.
  help      Inspect the named cause and its __check_auth call.

✓ replay: trap reproduced · testnet / ledger 5670652
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/auth-error --trace
```

```text
sororewind  b5f65d…00a0  testnet
ledger 5670652 · protocol 30 · 2026-11-11 06:01:43 UTC

findings
  error      the transaction failed: auth error InvalidAction in transfer
             A custom account rejected authorization and the host surfaced its contract error.
             check (not verified): Inspect the named cause and its __check_auth call.
             check (not verified): Check the account's authorization rules and the signed invocation tree.

✓ replay matches network
  on-chain  trapped
  local     trapped

where it broke
  auth error InvalidAction
  "failed account authentication with error [CDMBYMTH4BAE3CEFR6XNKCMZD6D7JGKOTKJW742KMOMQH5ASHRIWLAPX, contract error #3]"
  in CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC::transfer (depth 0)
  caused by contract error #3 · InsufficientSignatures
  "escalating Ok(ScErrorType::Contract) frame-exit to Err"
  in CDMBYMTH4BAE3CEFR6XNKCMZD6D7JGKOTKJW742KMOMQH5ASHRIWLAPX::__check_auth (depth 1)

call tree
CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC::transfer(CDMBYMTH4BAE3CEFR6XNKCMZD6D7JGKOTKJW742KMOMQH5ASHRIWLAPX, GD4DZC7H3D4YCJOETIMPKVX2Z67K3HMGZKKIIUTCFLXOYS44LUYUYF66, 10000000)  (no return)
└─ CDMBYMTH4BAE3CEFR6XNKCMZD6D7JGKOTKJW742KMOMQH5ASHRIWLAPX::__check_auth(0x856c8c546bb9759c…(32 bytes), void, [[Contract, {args: [CDMBYMTH4BAE3CEFR6XNKCMZD6D7JGKOTKJW742KMOMQH5ASHRIWLAPX, GD4DZC7H3D4YCJOETIMPKVX2Z67K3HMGZKKIIUTCFLXOYS44LUYUYF66, 10000000], contract: CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC, fn_name: transfer}]])  ✗
```

## auth-check-auth

A custom account rejects authorization in `__check_auth` with `SpendingLimitExceeded`. The report shows that error as the cause of the outer authorization failure.

Original network `testnet` and transaction `9340ee7cce6d7d0782ccdcea7e97f61c4d4aa5173166fe086c239e07672e5a96`.

```bash
sororewind --fixture fixtures/auth-check-auth
```

Expected output (exit status `0`).

```text
error[SRW1002]: Authorization failed
 --> CDLZF…GCYSC::transfer()

  rejected  SpendingLimitExceeded (#3) in __check_auth
  host      auth/InvalidAction
  cause     A custom account rejected authorization and the host surfaced its contract error.
  help      Inspect the named cause and its __check_auth call.

✓ replay: trap reproduced · testnet / ledger 5549745
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/auth-check-auth --trace
```

```text
sororewind  9340ee…5a96  testnet
ledger 5549745 · protocol 30 · 2026-11-04 06:06:05 UTC

findings
  error      the transaction failed: auth error InvalidAction in transfer
             A custom account rejected authorization and the host surfaced its contract error.
             check (not verified): Inspect the named cause and its __check_auth call.
             check (not verified): Check the account's authorization rules and the signed invocation tree.

✓ replay matches network
  on-chain  trapped
  local     trapped

where it broke
  auth error InvalidAction
  "failed account authentication with error [CAAHLKA4A5IXI6WXVIL65F5P7ORPSFWY74EZMKHRK3V6YY23L75QSI7B, contract error #3]"
  in CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC::transfer (depth 0)
  caused by contract error #3 · SpendingLimitExceeded
  "escalating Ok(ScErrorType::Contract) frame-exit to Err"
  in CAAHLKA4A5IXI6WXVIL65F5P7ORPSFWY74EZMKHRK3V6YY23L75QSI7B::__check_auth (depth 1)

call tree
CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC::transfer(CAAHLKA4A5IXI6WXVIL65F5P7ORPSFWY74EZMKHRK3V6YY23L75QSI7B, GDHBFWHBW34PIFJXB2M6AUA7ZMSULXVXRRWKIYTRLC4KFYKTMKOZR6R2, 10000000)  (no return)
└─ CAAHLKA4A5IXI6WXVIL65F5P7ORPSFWY74EZMKHRK3V6YY23L75QSI7B::__check_auth(0x10b75316aa524fc5…(32 bytes), void, [[Contract, {args: [CAAHLKA4A5IXI6WXVIL65F5P7ORPSFWY74EZMKHRK3V6YY23L75QSI7B, GDHBFWHBW34PIFJXB2M6AUA7ZMSULXVXRRWKIYTRLC4KFYKTMKOZR6R2, 10000000], contract: CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC, fn_name: transfer}]])  ✗
```

## budget-error

The host traps after the transaction exceeds its resource limit.

Original network `testnet` and transaction `608924e5d6fe4111acf39ead2605bbdcfcdf1e06c3b288e11595fd0b95eec093`.

```bash
sororewind --fixture fixtures/budget-error
```

Expected output (exit status `0`).

```text
error[SRW1003]: Resource limit exceeded
 --> CCQ2V…T47BD::__check_auth()

  host     budget/ExceededLimit
  message  escalating error to VM trap from failed host function call: verify_sig_ed25519
  cause    The invocation exceeded a resource limit.
  help     Check the budget section and diagnostic message for the resource that ran out.

✓ replay: failure reproduced (resource limit exceeded) · testnet / ledger 5670060
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/budget-error --trace
```

```text
sororewind  608924…c093  testnet
ledger 5670060 · protocol 30 · 2026-11-11 05:12:23 UTC

findings
  error      the transaction failed: budget error ExceededLimit in __check_auth
             The invocation exceeded a resource limit.
             check (not verified): Check the budget section and diagnostic message for the resource that ran out.

✓ replay matches network
  on-chain  resource limit exceeded
  local     resource limit exceeded

where it broke
  budget error ExceededLimit
  "escalating error to VM trap from failed host function call: verify_sig_ed25519"
  in CCQ2VQX3QXE6OXXTVN77XTLKMWFUKW7HJAENIPEELVRIU7JSI2TT47BD::__check_auth (depth 1)

call tree
CBELZBFWB34SBDC6BUXD5MFG7KQBVC4L6K6HE7QJBPL72L3OTR4RO5XK::set_authorized_router(CCQ2VQX3QXE6OXXTVN77XTLKMWFUKW7HJAENIPEELVRIU7JSI2TT47BD, CC3B4UP4AXCW4IMJCDXIT3Y7CFW7QFTCJXPSHYNKLQEDFHZA76EFEWGS)  (no return)
└─ CCQ2VQX3QXE6OXXTVN77XTLKMWFUKW7HJAENIPEELVRIU7JSI2TT47BD::__check_auth(0x6f438fc9a7f23359…(32 bytes), [{public_key: 0x891e7ed9bb78020d…(32 bytes), signature: 0x5fb904e09992b298…(64 bytes)}], [[Contract, {args: [CCQ2VQX3QXE6OXXTVN77XTLKMWFUKW7HJAENIPEELVRIU7JSI2TT47BD, CC3B4UP4AXCW4IMJCDXIT3Y7CFW7QFTCJXPSHYNKLQEDFHZA76EFEWGS], contract: CBELZBFWB34SBDC6BUXD5MFG7KQBVC4L6K6HE7QJBPL72L3OTR4RO5XK, fn_name: set_authorized_router}]])  ✗
```

## storage-error

A withdrawal tries to access a contract data key outside the declared footprint.

Original network `testnet` and transaction `974594c7b6fd58071d6b589a84ebc7351eae3c22cacceca8b88c1c2c431ceeae`.

```bash
sororewind --fixture fixtures/storage-error
```

Expected output (exit status `0`).

```text
error[SRW1001]: Undeclared storage access
 --> CBLLS…ZSMCM::withdraw_position()

  key    [UserRewardState, GAEGW…JD4BM]
  cause  The contract accessed a ledger key outside the declared transaction footprint.
  help   Check the key in the diagnostic against the simulated read-only and read-write footprint.

✓ replay: trap reproduced · testnet / ledger 5672305
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/storage-error --trace
```

```text
sororewind  974594…eeae  testnet
ledger 5672305 · protocol 30 · 2026-11-11 08:19:28 UTC

findings
  error      the transaction failed: storage error ExceededLimit in withdraw_position
             The contract accessed a ledger key outside the declared transaction footprint.
             check (not verified): Check the key in the diagnostic against the simulated read-only and read-write footprint.

✓ replay matches network
  on-chain  trapped
  local     trapped

where it broke
  storage error ExceededLimit
  "trying to access contract data key outside of the footprint [CBLLSKUH6N6HGFV5MSAMMJWJFYNUFEH7EGH2T4HJKOVMIZNJ23BZSMCM, [UserRewardState, GAEGW4O6ZSHPSVPJPT3WW4IBY2KKSCNDMORU7N5PK54WMRACVX7JD4BM]]"
  in CBLLSKUH6N6HGFV5MSAMMJWJFYNUFEH7EGH2T4HJKOVMIZNJ23BZSMCM::withdraw_position (depth 0)

call tree
CBLLSKUH6N6HGFV5MSAMMJWJFYNUFEH7EGH2T4HJKOVMIZNJ23BZSMCM::withdraw_position(GAEGW4O6ZSHPSVPJPT3WW4IBY2KKSCNDMORU7N5PK54WMRACVX7JD4BM, 59720, 60140, 854358050, [403326, 177772126])  ✗
    · VM call trapped with HostError [withdraw_position, storage error ExceededLimit]
```

## refundable-fee

The host completes the invocation, then stellar-core rejects it because the refundable fee cannot cover storage rent. The replay also reports a rent-related setting that changed since the transaction.

Original network `testnet` and transaction `8a5229c1e8b7582ba6384f830216b4711a837c7b7e13d1b6700aedb3398011e0`.

```bash
sororewind --fixture fixtures/refundable-fee
```

Expected output (exit status `0`).

```text
error[SRW1007]: Insufficient refundable fee

  host     budget/ExceededLimit
  message  refundable resource fee was not sufficient to cover the ledger storage rent: {} > {} [8992, 5119]
  cause    The refundable fee could not cover the rent or events charged for this invocation.
  help     Compare the simulated refundable fee with the transaction budget and storage changes.

✓ replay: failure reproduced (insufficient refundable fee) · testnet / ledger 5678910
  ! the replay rests on 1 unverified input
  --trace shows the call tree and the evidence
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/refundable-fee --trace
```

```text
sororewind  8a5229…11e0  testnet
ledger 5678910 · protocol 30 · 2026-11-11 17:29:53 UTC

findings
  error      the transaction failed: budget error ExceededLimit
             The refundable fee could not cover the rent or events charged for this invocation.
             check (not verified): Compare the simulated refundable fee with the transaction budget and storage changes.
  warning    network setting changed after the transaction: LiveSorobanStateSizeWindow

✓ replay matches network
  on-chain  insufficient refundable fee
  local     insufficient refundable fee
⚠ the match rests on state that could not be verified:
  · LiveSorobanStateSizeWindow — network setting changed after the transaction; the replay used its current value
⚠ network settings changed since this transaction ran: LiveSorobanStateSizeWindow

where it broke
  budget error ExceededLimit
  "refundable resource fee was not sufficient to cover the ledger storage rent: {} > {} [8992, 5119]"

call tree
CBDVQKYEN6QMRGQZC77DFYEQXQHDMCVJ3TPBJKNERJVMIESA6GQT44LG::relay_pyth(0xe4bd474d4e2bd8d0…(295 bytes))
└─ CAYFT5JE3UQTKT4Q6ZOZK4FXVYVT6RE3MFC7STA4UB6WAEGBT65MRU52::verify_update(0xe4bd474d4e2bd8d0…(295 bytes))
```

## rebuilt-entry

An oracle update fails with a footprint error. The replay reconstructs the earlier value of a ledger entry from recorded ledger metadata. Add `-v` to see the rebuilt entry in the footprint.

Original network `testnet` and transaction `ce4e874b58dd7d30d6f861e8fccbace5065cc6d4072fe2badc68feeaf705ce44`.

```bash
sororewind --fixture fixtures/rebuilt-entry
```

Expected output (exit status `0`).

```text
error[SRW1001]: Undeclared storage access
 --> CD4KF…GXOPW::write_prices()

  key    "BTC"
  cause  The contract accessed a ledger key outside the declared transaction footprint.
  help   Check the key in the diagnostic against the simulated read-only and read-write footprint.

✓ replay: trap reproduced · testnet / ledger 5679032
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/rebuilt-entry --trace
```

```text
sororewind  ce4e87…ce44  testnet
ledger 5679032 · protocol 30 · 2026-11-11 17:40:03 UTC

findings
  error      the transaction failed: storage error ExceededLimit in write_prices
             The contract accessed a ledger key outside the declared transaction footprint.
             check (not verified): Check the key in the diagnostic against the simulated read-only and read-write footprint.

✓ replay matches network
  on-chain  trapped
  local     trapped

where it broke
  storage error ExceededLimit
  "trying to access contract data key outside of the footprint [CD4KFB23CQLJ47RIPESVBTQ444R75M6QVEZULWXHHFYYZT7SS2VGXOPW, \"BTC\"]"
  in CD4KFB23CQLJ47RIPESVBTQ444R75M6QVEZULWXHHFYYZT7SS2VGXOPW::write_prices (depth 0)

call tree
CD4KFB23CQLJ47RIPESVBTQ444R75M6QVEZULWXHHFYYZT7SS2VGXOPW::write_prices(GBV54BUAQBFAS6WIRKGURXXCMXWALH4OYBCYE75VBHROJLEKJ4LOZTFB, ["BTC"], 0x4254430000000000…(335 bytes))  ✗
    · VM call trapped with HostError [write_prices, storage error ExceededLimit]
```

## token-deauthorized

The issuer froze the token held by a lending pool, so a withdrawal from the pool fails with `BalanceDeauthorizedError`.

Original network `testnet` and transaction `aa48350649e999088ab9a3ca8807cd40154ff42ce8d9df5619f4359c66e791da`.

```bash
sororewind --fixture fixtures/token-deauthorized
```

Expected output (exit status `0`).

```text
error[SRW1004]: Contract returned an error
 --> CBSNG…DLBKW::transfer()

  error    BalanceDeauthorizedError (#11)
  message  balance is deauthorized
  cause    The token's issuer has not authorized one of the balances, or has revoked it.
  help     Call the token's `authorized` function for the sender and the receiver.

✓ replay: trap reproduced · testnet / ledger 6506548
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/token-deauthorized --trace
```

```text
sororewind  aa4835…91da  testnet
ledger 6506548 · protocol 30 · 2026-12-29 15:00:01 UTC

findings
  error      the transaction failed: contract error #11 (BalanceDeauthorizedError) in transfer
             The token's issuer has not authorized one of the balances, or has revoked it.
             check (not verified): Call the token's `authorized` function for the sender and the receiver.

✓ replay matches network
  on-chain  trapped
  local     trapped

where it broke
  contract error #11 · BalanceDeauthorizedError
  "balance is deauthorized"
  in CBSNG6NIFXYMQM65ACTAF2MPXHV6W3Y2JKQIDSLIM4KOL23B2AUDLBKW::transfer (depth 1)

call tree
CDZPYJGCGUAOTDJX6RCCNZHYCWLMXOK67KIP4OLFBDT6YK2TEVCTVRYR::submit(GAMPPOZ2XFGZPNLHLIYKRWH2HYY5TYNTPIIHPXWKSU7CIQWES3KRKRBE, GAMPPOZ2XFGZPNLHLIYKRWH2HYY5TYNTPIIHPXWKSU7CIQWES3KRKRBE, GAMPPOZ2XFGZPNLHLIYKRWH2HYY5TYNTPIIHPXWKSU7CIQWES3KRKRBE, [{address: CBSNG6NIFXYMQM65ACTAF2MPXHV6W3Y2JKQIDSLIM4KOL23B2AUDLBKW, amount: 10000000000, request_type: 3}])  (no return)
    · VM call trapped with HostError [submit, contract error #11]
└─ CBSNG6NIFXYMQM65ACTAF2MPXHV6W3Y2JKQIDSLIM4KOL23B2AUDLBKW::transfer(CDZPYJGCGUAOTDJX6RCCNZHYCWLMXOK67KIP4OLFBDT6YK2TEVCTVRYR, GAMPPOZ2XFGZPNLHLIYKRWH2HYY5TYNTPIIHPXWKSU7CIQWES3KRKRBE, 10000000000)  ✗
```

## token-insufficient-balance

The issuer clawed back most of the token held by a lending pool, so a withdrawal fails with `BalanceError`: the message shows what is left and what was asked for.

Original network `testnet` and transaction `eafccbb1dc82e2ff46167d7eeba488705b1f8769672ffd0e5fd55bcb82ffb41a`.

```bash
sororewind --fixture fixtures/token-insufficient-balance
```

Expected output (exit status `0`).

```text
error[SRW1004]: Contract returned an error
 --> CBSNG…DLBKW::transfer()

  error    BalanceError (#10)
  message  balance is not sufficient to spend [{amount: 250000000000, authorized: true, clawback: true}, 300000000000]
  cause    The holder has less of the token than the call tried to spend.
  help     Compare the balance and the amount in the message, in the token's smallest unit.

✓ replay: trap reproduced · testnet / ledger 6506551
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/token-insufficient-balance --trace
```

```text
sororewind  eafccb…b41a  testnet
ledger 6506551 · protocol 30 · 2026-12-29 15:00:16 UTC

findings
  error      the transaction failed: contract error #10 (BalanceError) in transfer
             The holder has less of the token than the call tried to spend.
             check (not verified): Compare the balance and the amount in the message, in the token's smallest unit.
             check (not verified): Check whether the issuer clawed back part of the balance.

✓ replay matches network
  on-chain  trapped
  local     trapped

where it broke
  contract error #10 · BalanceError
  "balance is not sufficient to spend [{amount: 250000000000, authorized: true, clawback: true}, 300000000000]"
  in CBSNG6NIFXYMQM65ACTAF2MPXHV6W3Y2JKQIDSLIM4KOL23B2AUDLBKW::transfer (depth 1)

call tree
CDZPYJGCGUAOTDJX6RCCNZHYCWLMXOK67KIP4OLFBDT6YK2TEVCTVRYR::submit(GAMPPOZ2XFGZPNLHLIYKRWH2HYY5TYNTPIIHPXWKSU7CIQWES3KRKRBE, GAMPPOZ2XFGZPNLHLIYKRWH2HYY5TYNTPIIHPXWKSU7CIQWES3KRKRBE, GAMPPOZ2XFGZPNLHLIYKRWH2HYY5TYNTPIIHPXWKSU7CIQWES3KRKRBE, [{address: CBSNG6NIFXYMQM65ACTAF2MPXHV6W3Y2JKQIDSLIM4KOL23B2AUDLBKW, amount: 300000000000, request_type: 3}])  (no return)
    · VM call trapped with HostError [submit, contract error #10]
└─ CBSNG6NIFXYMQM65ACTAF2MPXHV6W3Y2JKQIDSLIM4KOL23B2AUDLBKW::transfer(CDZPYJGCGUAOTDJX6RCCNZHYCWLMXOK67KIP4OLFBDT6YK2TEVCTVRYR, GAMPPOZ2XFGZPNLHLIYKRWH2HYY5TYNTPIIHPXWKSU7CIQWES3KRKRBE, 300000000000)  ✗
```

## mainnet-auth-error

An authorization failure recorded on mainnet at protocol 29 exercises the older embedded host.

Original network `mainnet` and transaction `75530fdcfa3d273b7e6967655b7827e302ded30cdafcd2b5fcd69b4b22eb2fc9`.

```bash
sororewind --fixture fixtures/mainnet-auth-error
```

Expected output (exit status `0`).

```text
error[SRW1002]: Authorization failed
 --> CBBMQ…IBUCV::swap()

  host     auth/ExistingValue
  message  nonce already exists for address [GBOT3…CDPLR]
  cause    The authorization check encountered an existing value, such as a consumed nonce.
  help     Check the diagnostic message and the account's nonce, then compare with fresh simulation.

✓ replay: trap reproduced · mainnet / ledger 65424472
  ! the replay rests on 2 unverified inputs
  --trace shows the call tree and the evidence
```

With `--trace`, the narrative and the call tree:

```bash
sororewind --fixture fixtures/mainnet-auth-error --trace
```

```text
sororewind  75530f…2fc9  mainnet
ledger 65424472 · protocol 29 · 2026-11-11 14:46:42 UTC

findings
  error      the transaction failed: auth error ExistingValue in swap
             The authorization check encountered an existing value, such as a consumed nonce.
             check (not verified): Check the diagnostic message and the account's nonce, then compare with fresh simulation.
  warning    changed after the transaction and could not be rebuilt: account GBOT34TBVIIOXU3YIWU4ZA7H44EIXTUCHMNB6J5QMRKSU3M4R3HCDPLR, trustline GBOT34TBVIIOXU3YIWU4ZA7H44EIXTUCHMNB6J5QMRKSU3M4R3HCDPLR USDC:G…KZVN

✓ replay matches network
  on-chain  trapped
  local     trapped
⚠ the match rests on state that could not be verified:
  · account GBOT34TBVIIOXU3YIWU4ZA7H44EIXTUCHMNB6J5QMRKSU3M4R3HCDPLR — changed after the transaction; the replay used its current value (not rebuilt: their history goes back more than 24 changes from the current state)
  · trustline GBOT34TBVIIOXU3YIWU4ZA7H44EIXTUCHMNB6J5QMRKSU3M4R3HCDPLR USDC:G…KZVN — changed after the transaction; the replay used its current value (not rebuilt: their history goes back more than 24 changes from the current state)

where it broke
  auth error ExistingValue
  "nonce already exists for address [GBOT34TBVIIOXU3YIWU4ZA7H44EIXTUCHMNB6J5QMRKSU3M4R3HCDPLR]"
  in CBBMQBNHB2FYVZYV7VNHOJHUMTFJLR4PUMRVQYNW6RHIKZO2NQMIBUCV::swap (depth 0)

call tree
CBBMQBNHB2FYVZYV7VNHOJHUMTFJLR4PUMRVQYNW6RHIKZO2NQMIBUCV::swap(GBOT34TBVIIOXU3YIWU4ZA7H44EIXTUCHMNB6J5QMRKSU3M4R3HCDPLR, 0, 1, 64218578144, 9573121722)  ✗
    · VM call trapped with HostError [swap, auth error ExistingValue]
```

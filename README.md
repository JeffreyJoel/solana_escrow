# Solana Escrow

An SPL token escrow built with Anchor. A maker locks an amount of token A in a vault and specifies how much of token B they want in return. Anyone can fulfill the trade by sending the requested token B and receiving the deposited token A. The maker can cancel and reclaim their deposit at any time before it is taken.

Program ID: `8FZVSSDEVhDyN16LoCLDqs4bLXU7E8csjdFpQcpTmfrq`

Supports both Token and Token-2022 mints via `token_interface`.

## Instructions

- `make(seed, deposit, receive)`: creates the escrow PDA, opens an associated token account vault owned by the escrow, and transfers `deposit` of `mint_a` from the maker into the vault. The maker chooses `seed` (any `u64`) to allow multiple open escrows per wallet.
- `take`: transfers `receive` of `mint_b` from the taker to the maker, then sends the vaulted `mint_a` to the taker and closes the vault and escrow accounts.
- `refund`: returns the vaulted `mint_a` to the maker and closes the vault and escrow accounts.

## Accounts

`Escrow` (PDA, seeds = `["escrow", maker, seed]`):

| Field    | Type     |
|----------|----------|
| `seed`   | `u64`    |
| `maker`  | `Pubkey` |
| `mint_a` | `Pubkey` |
| `mint_b` | `Pubkey` |
| `receive`| `u64`    |
| `bump`   | `u8`     |

The vault is the associated token account of the escrow PDA for `mint_a`.

## Layout

```
programs/solana_escrow/src/
  lib.rs            program entrypoints (make, take, refund)
  instructions/     make.rs, take.rs, refund.rs
  state.rs          Escrow account
  constants.rs      PDA seeds
  error.rs          custom errors
```

## Build and test

```
anchor build
anchor test
```

Tests live in `programs/solana_escrow/tests/`.

![Passing tests](Passing%20tests.png)

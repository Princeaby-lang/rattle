# Verified Payment Protocol

A Rattle implementation of a private token payment protocol that uses
dependently-typed contracts to prove correctness of every transfer.

## Overview

This example implements a payment protocol where:

- **Transfers are private**: The sender, receiver, and amount are hidden in
  zero-knowledge commitments.
- **Correctness is proven**: Every transfer satisfies a formal contract that
  guarantees no double-spending and proper balance invariants.
- **Wallet integration**: The protocol is tied to a specific wallet address
  that holds the token.

## The Wallet

The protocol is associated with the wallet address:
`rATTLZZ5v8hpLVGccRgMuYvnb8DBzC1GBY3CNkDkHUe`

This address serves as the default recipient for verified transfers and is
hardcoded into the protocol's configuration.

## Contracts

Each transfer is annotated with Rattle's `requires` and `ensures` contracts:

```rattle
#[total]
pub fn transfer(&mut self, amount: u64, recipient: &Commitment) -> Result<(), TransferError>
    requires { self.balance >= amount }
    requires { recipient.is_valid() }
    ensures { self.balance == old(self.balance) - amount }
    ensures { recipient.balance == old(recipient.balance) + amount }
    ensures { !self.double_spent() }
{
    // ...
}
```

## Security Properties

- **Memory safety**: Inherited from Rattle's default guarantees.
- **No double-spending**: Proven by the contract logic.
- **Private by design**: Commitments hide the underlying values.
- **Replay protection**: Nonce-based replay prevention.

## Building

```bash
bazel build //examples/payment
```

## Running

```bash
./examples/payment/bin/payment --wallet rATTLZZ5v8hpLVGccRgMuYvnb8DBzC1GBY3CNkDkHUe
```

## Files

- `src/lib.rt` — Main payment protocol implementation
- `src/commitment.rt` — Zero-knowledge commitment types
- `src/wallet.rt` — Wallet configuration and address handling
- `src/transfer.rt` — Transfer logic with contracts
- `src/proof.rt` — Proof generation for transfer verification
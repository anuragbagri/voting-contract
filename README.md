# Voting Contract

A Solana smart contract for decentralized voting using [Anchor](https://book.anchor-lang.com/). This contract allows users to create polls, register candidates, and vote securely.

## Project Structure

- `programs/voting-contract/` - Rust smart contract source code
  - `src/`
    - `instructions/` - Handlers for poll creation, candidate registration, voting, and initialization
    - `states/` - Account state definitions (Poll, Candidate, Voter, etc.)
    - `error/` - Custom error codes
    - `lib.rs` - Program entry point ([lib.rs](programs/voting-contract/src/lib.rs))

## Features

- **Initialize**: Sets up counter and registrations accounts.
- **Create Poll**: Allows users to create a new poll with a description and time window.
- **Register Candidate**: Users can register as candidates for a poll.
- **Vote**: Users can vote for registered candidates within the poll's active period.

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/)
- [Rust](https://www.rust-lang.org/tools/install)
- [Anchor](https://book.anchor-lang.com/chapter_1/installation.html)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)

### Build

```sh
anchor build
```

### Deploy

```sh
anchor deploy
```

Or use the migration script:

```sh
anchor run deploy
```

### Test

```sh
anchor test
```

## Usage

See [tests/voting-contract.ts](tests/voting-contract.ts) for example usage with the Anchor TypeScript client.

## Program Entrypoints

- [`initialize`](programs/voting-contract/src/lib.rs)
- [`create_poll`](programs/voting-contract/src/lib.rs)
- [`register_candidate`](programs/voting-contract/src/lib.rs)
- [`vote`](programs/voting-contract/src/lib.rs)

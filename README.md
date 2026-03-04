# rcontact - Contact Book CLI

## Setup
- Install Rust + Cargo
- Clone repo
- Run commands below

## Build
```bash
cargo build

## Run
cargo run -- list

## Install
cargo install --path .

## Example

```bash
rcontact add --name "John Doe" --phone "0771234567" --email "[EMAIL_ADDRESS]"
```

```bash
rcontact list
```

```bash
rcontact search --name "John Doe"
```

```bash
rcontact delete --id 1
```

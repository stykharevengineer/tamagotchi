# Tamagoči v termináli

Semestrálna práca z jazyka Rust. Program, v ktorom žije virtuálne zvieratko
a používateľ sa oň stará.

## Stav projektu

Hotová je základná štruktúra. Program zatiaľ iba vypíše počiatočné štatistiky.

Plánované:

- logika zvieratka a ukladanie stavu do JSON,
- terminálové rozhranie s ovládaním klávesmi F, P, S a Q,
- dokumentácia s UML diagramom.

## Štruktúra

- `pet_core`: knižnica s logikou zvieratka a jednotkovými testami
- `pet_app`: spustiteľná aplikácia, ktorá knižnicu používa

## Preklad a spustenie

Potrebný je Rust 1.85 alebo novší (<https://rustup.rs>).

```sh
cargo build
cargo run -p pet_app
```

## Testy a kontrola kódu

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets
```

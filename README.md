# Tamagoči v termináli

Semestrálna práca z jazyka Rust. Program, v ktorom žije virtuálne zvieratko
a používateľ sa oň stará.

## Ovládanie

Po spustení sa zobrazí menu. Vyberieš si zvieratko, dáš mu meno a hra sa začne.
Ak už máš uložené zvieratko, môžeš pokračovať s ním.

V menu:

- `W` a `S` alebo šípky: pohyb v zozname
- `Enter`: potvrdiť
- `Esc`: späť alebo koniec

V hre:

- `W`: nakŕmiť (hlad klesne)
- `A`: hrať sa (nálada stúpne, energia klesne)
- `S`: uložiť spať (energia sa obnoví)
- `D`: založiť nové zvieratko, ak staré zomrelo
- `Esc`: uložiť a skončiť

## Ako plynie čas

Kým je program spustený, jedna sekunda je jedna minúta v živote zvieratka.
Kým je vypnutý, čas plynie normálne. Stav sa ukladá do súboru `pet.json`.

## Štruktúra

- `pet_core`: knižnica s logikou zvieratka a jednotkovými testami
- `pet_app`: spustiteľná aplikácia, ktorá knižnicu používa
- `pet_app/assets`: obrázky zvieratka v textových súboroch, snímky animácie
  oddeľuje riadok `---`

## Preklad a spustenie

Potrebný je Rust 1.90 alebo novší (<https://rustup.rs>).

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

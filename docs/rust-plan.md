# Plán: zoznámiť sa s Rustom

Cieľ: vedieť čítať a písať bežný Rust kód, ktorý prejde `cargo clippy`, a rozumieť, čo robí Laravel Rust pod kapotou.
Checkpoint: marec 2027. Začiatok: 2. 12. 2026.

Pravidlá:
- Kód píšeš ty. Po každom kroku pošli diff na review.
- Pred každým review spusti `cargo fmt` a `cargo clippy --all-targets`.
- Krok je hotový až keď spĺňa „Hotovo keď“.

---

## Fáza 0: Setup (1 večer)

1. Over toolchain: `rustup`, `cargo`, `rust-analyzer` v editore, `clippy`, `rustfmt`.
2. V tomto repozitári spusti `cargo test` a `cargo clippy --all-targets`.
3. Spusti appku (`cargo run`) a otvor ju v prehliadači.
4. Prečítaj `docs/structure.md` vo frameworku (nainštalované docs pre `laravel-rust` 0.1.4).

Hotovo keď: testy aj clippy prejdú a vieš povedať, čo je v `src/app.rs`, `src/routes/` a `src/http/handlers/`.

## Fáza 1: Základy jazyka mimo frameworku (dec 2026, ~2 týždne)

1. Prečítaj The Rust Book, kapitoly 1–6: ownership, borrowing, `String` vs `&str`, struct, enum, `match`.
2. Urob prvú polovicu Rustlings, len témy z týchto kapitol.
3. Vytvor samostatný crate `playground/` mimo tohto repozitára.
4. Mini projekt: CLI, ktoré načíta textový súbor (napr. log) a vypíše štatistiky (počty riadkov, top hodnoty).

Hotovo keď: CLI funguje, nemá `unwrap()` mimo testov, má aspoň 3 unit testy a clippy nemá warningy.

## Fáza 2: Chyby, traity, kolekcie (dec 2026 – jan 2027, ~2 týždne)

1. The Rust Book, kapitoly 7–10: moduly, kolekcie, error handling, generics, traits, lifetimes.
2. Rustlings: zvyšné témy k týmto kapitolám.
3. Rozšír CLI: vlastný error typ cez `thiserror`, rozdelenie do modulov, argumenty z príkazového riadku.
4. Prečítaj si, kedy `thiserror` a kedy `anyhow`.

Hotovo keď: CLI vracia zmysluplné chyby (zlý súbor, zlý formát), nemá zbytočné `clone()`, a vieš vysvetliť každú lifetime anotáciu, ktorú si napísal.

## Fáza 3: Iterátory, closures, smart pointers (jan 2027, ~1 týždeň)

1. The Rust Book, kapitoly 13 a 15.
2. Prepíš spracovanie v CLI na iterátory namiesto ručných cyklov.
3. Over si rozdiel `Box`, `Rc`, `Arc` na príklade, nie v produkčnom kóde.

Hotovo keď: hlavná logika CLI je iterátorová a vieš povedať, prečo nepotrebuješ `Rc<RefCell<>>`.

## Fáza 4: Async a Tokio (jan 2027, ~1–2 týždne)

1. The Rust Book, kapitoly 16–17: concurrency a async.
2. Prejdi oficiálny Tokio tutorial.
3. Mini projekt v `playground/`: program, ktorý paralelne stiahne niekoľko URL a vypíše výsledky a časy.

Hotovo keď: požiadavky bežia súbežne, chyba jednej URL nezhodí ostatné a nikde nie je blokujúce volanie v async kóde.

## Fáza 5: Laravel Rust bez DB (feb 2027, ~2 týždne)

1. V tomto repozitári prečítaj framework docs: `routing.md`, `handlers.md`, `responses.md`, `validation.md`, `errors.md`, `testing.md`.
2. Pridaj 2–3 API endpointy v `src/routes/api.rs`, ktoré nepotrebujú databázu (napr. výpočet alebo konverzia so vstupom a validáciou).
3. Ku každému endpointu napíš feature test vrátane chybového prípadu (422, 404).
4. Spusti `laravel route:list` a skontroluj, čo si pridal.

Hotovo keď: endpointy majú validovaný vstup, vracajú JSON, testy prejdú a nevieš nájsť miesto, kde by si písal „PHP v Ruste“.

## Fáza 6: Laravel Rust s Postgres (feb – mar 2027, ~2–3 týždne)

1. Prečítaj `database.md`, `migrations.md`, `models.md`, `queries.md`, `factories.md`.
2. Nastav lokálny Postgres a `DATABASE_URL` v `.env` (nikdy necommituj).
3. Navrhni jeden malý resource (napr. poznámky alebo úlohy): migrácia, model, factory.
4. Sprav CRUD API (`index`, `show`, `store`, `update`, `destroy`) s validáciou.
5. Feature testy pre každú akciu.

Hotovo keď: CRUD funguje, testy bežia proti DB, migrácie sú forward-only a review nemá blokujúce pripomienky.

## Checkpoint (marec 2027)

- Vieš bez návodu založiť crate, napísať modul s testami a error typom.
- Vieš vysvetliť ownership, borrowing a lifetimes na vlastnom kóde.
- Máš v tomto repozitári funkčné API s DB a testami, ktoré by si ukázal klientovi alebo vo portfóliu.
- Máš zoznam vecí, ktoré vo frameworku chýbajú alebo nefungujú, ako podklad pre upstream issues.

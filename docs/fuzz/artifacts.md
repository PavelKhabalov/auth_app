# Реестр артефактов

Все артефакты кампании находятся в `docs/fuzz/appendix/`.

## Фактический реестр по инструментам

### cargo-fuzz

- Корпус: `docs/fuzz/appendix/crashes/cargo-fuzz/corpus/` (231 файла в текущем снимке).
- Каталог артефактов: `docs/fuzz/appendix/crashes/cargo-fuzz/artifacts/`
- Фактический артефакт:
  - `slow-unit-63ddaa0a50b3b97f4d54b31ba5a2b464316fbc06`
- Статус crash: **не обнаружен**.
- Статус slow-unit: **обнаружен (1 файл)**.

### afl.rs

- Рабочий каталог: `docs/fuzz/appendix/crashes/afl/out/default/`
- Corpus queue: `docs/fuzz/appendix/crashes/afl/out/default/queue/` (191 файл в текущем снимке).
- Crash-каталог: `docs/fuzz/appendix/crashes/afl/out/default/crashes/` (**пусто**).
- Hang-каталог: `docs/fuzz/appendix/crashes/afl/out/default/hangs/`
- Фактический hang:
  - `id:000000,src:000162,time:22293,execs:94766,op:havoc,rep:1`
- Статус crash: **не обнаружен**.
- Статус timeout/hang: **обнаружен (1 файл)**.

### honggfuzz-rs

- Workspace: `docs/fuzz/appendix/crashes/honggfuzz/workspace/`
- Входы/юниты: `docs/fuzz/appendix/crashes/honggfuzz/workspace/auth-app-honggfuzz/input/` (69 файлов `.honggfuzz.cov`).
- Файлы crash в workspace: **не обнаружены**.
- Статус crash: **не обнаружен**.
- Статус timeout: **не обнаружен** (по summary лога).

## Логи и отчеты

- Логи запусков:
  - `docs/fuzz/appendix/logs/cargo-fuzz.log`
  - `docs/fuzz/appendix/logs/afl.log`
  - `docs/fuzz/appendix/logs/honggfuzz.log`
- Человекочитаемые per-tool отчеты:
  - `docs/fuzz/appendix/reports/cargo-fuzz.md`
  - `docs/fuzz/appendix/reports/afl.md`
  - `docs/fuzz/appendix/reports/honggfuzz.md`

## Минимальные replay-команды

### cargo-fuzz (slow-unit)

```bash
cargo fuzz run auth_inputs --manifest-path fuzz/Cargo.toml docs/fuzz/appendix/crashes/cargo-fuzz/artifacts/slow-unit-63ddaa0a50b3b97f4d54b31ba5a2b464316fbc06
```

### afl.rs (hang/timeout)

```bash
cargo run --manifest-path fuzz/afl/Cargo.toml --bin auth-app-afl < "docs/fuzz/appendix/crashes/afl/out/default/hangs/id:000000,src:000162,time:22293,execs:94766,op:havoc,rep:1"
```

### honggfuzz-rs (шаблон на будущее)

```bash
./scripts/fuzz/replay_honggfuzz.sh docs/fuzz/appendix/crashes/honggfuzz/workspace/<crash_file>
```

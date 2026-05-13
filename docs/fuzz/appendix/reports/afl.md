# Отчет: afl.rs

## Что запускали

- Инструмент: `afl.rs` (`cargo afl`)
- Скрипт: `./scripts/fuzz/run.sh afl 30`
- Длительность по параметру: `30` секунд (`-V 30`)
- Источник запуска и параметров: `scripts/fuzz/run_afl.sh`
- Лог: `docs/fuzz/appendix/logs/afl.log`
- Техническая статистика: `docs/fuzz/appendix/crashes/afl/out/default/fuzzer_stats`

## Что получили (факты из лога и fuzzer_stats)

- Завершение по тайм-лимиту: `Time limit was reached`.
- Итоговая строка AFL:
  - `206 new corpus items found`
  - `34.27% coverage achieved`
  - `0 crashes saved`
  - `1 timeouts saved`
  - `total runtime ... 30 sec`
- Из `fuzzer_stats`:
  - `execs_done: 135183`
  - `execs_per_sec: 4505.65`
  - `corpus_count: 209`
  - `corpus_found: 206`
  - `saved_crashes: 0`
  - `saved_hangs: 1`

## Интерпретация результата

- AFL не обнаружил crash, но обнаружил один hang/timeout-кейс.
- Для короткого запуска получен заметный прирост корпуса (`+206`), что подтверждает полезность seed-базы.
- Hang следует рассматривать как кандидат на оптимизацию хранилища/логики обработки входа в harness.

## Артефакты и воспроизведение

- Рабочая директория AFL: `docs/fuzz/appendix/crashes/afl/out/default/`
- Каталог crash: `docs/fuzz/appendix/crashes/afl/out/default/crashes/` (пусто)
- Каталог hang: `docs/fuzz/appendix/crashes/afl/out/default/hangs/`
- Зафиксированный hang:
  - `docs/fuzz/appendix/crashes/afl/out/default/hangs/id:000000,src:000162,time:22293,execs:94766,op:havoc,rep:1`
- Воспроизведение hang:

```bash
cargo run --manifest-path fuzz/afl/Cargo.toml --bin auth-app-afl < "docs/fuzz/appendix/crashes/afl/out/default/hangs/id:000000,src:000162,time:22293,execs:94766,op:havoc,rep:1"
```

## Ссылки на источники

- `docs/fuzz/appendix/logs/afl.log`
- `docs/fuzz/appendix/crashes/afl/out/default/fuzzer_stats`
- `docs/fuzz/appendix/crashes/afl/out/default/hangs/id:000000,src:000162,time:22293,execs:94766,op:havoc,rep:1`

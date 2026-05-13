# Отчет: cargo-fuzz

## Что запускали

- Инструмент: `cargo-fuzz` (libFuzzer backend)
- Скрипт: `./scripts/fuzz/run.sh cargo-fuzz 30`
- Длительность по параметру: `30` секунд
- Источник запуска и параметров: `scripts/fuzz/run_cargo_fuzz.sh`
- Лог: `docs/fuzz/appendix/logs/cargo-fuzz.log`

## Что получили (факты из лога)

- Завершение: `DONE` и строка `Done 399581 runs in 33 second(s)`.
- Покрытие (cov): `192 -> 606`.
- Feature count (ft): `276 -> 1701`.
- Рост корпуса по логу: `corp: 3 -> 314`.
- Скорость к финалу: `exec/s: 12108`.
- Явные crash в логе не зафиксированы.
- Зафиксирован `slow-unit`:
  - `docs/fuzz/appendix/crashes/cargo-fuzz/artifacts/slow-unit-63ddaa0a50b3b97f4d54b31ba5a2b464316fbc06`

## Интерпретация результата

- Для 30-секундного прогона наблюдается значимый рост покрытия и корпуса, что указывает на рабочую мутационную динамику.
- `slow-unit` означает наличие медленного входа (пограничная производительность), но не подтверждает падение процесса.
- Поскольку crash не найден, основная ценность текущего запуска - расширение корпуса и выявление "тяжелого" тест-кейса.

## Артефакты и воспроизведение

- Корпус: `docs/fuzz/appendix/crashes/cargo-fuzz/corpus/`
- Артефакты: `docs/fuzz/appendix/crashes/cargo-fuzz/artifacts/`
- Проверка slow-unit вручную:

```bash
cargo fuzz run auth_inputs --manifest-path fuzz/Cargo.toml docs/fuzz/appendix/crashes/cargo-fuzz/artifacts/slow-unit-63ddaa0a50b3b97f4d54b31ba5a2b464316fbc06
```

## Ссылки на источники

- `docs/fuzz/appendix/logs/cargo-fuzz.log`
- `docs/fuzz/appendix/crashes/cargo-fuzz/artifacts/slow-unit-63ddaa0a50b3b97f4d54b31ba5a2b464316fbc06`

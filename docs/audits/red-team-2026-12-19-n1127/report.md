# Red-team pass — наряд №1127 (governor петли улучшения), 2026-12-19

Протокол №961: binary-level black-box. Зонды `.mlog` прогонялись против
двух кандидатных бинарников (`/tmp/rt/mlog-default` — DEFAULT-сборка,
`/tmp/rt/mlog-rsi` — `--features rsi-intercepts`) на обоих лейнах
исполнения (VM = `mlog run`, TW = `mlog run --reference`), режим
LLM-мока — явный opt-in `METALOGOS_MOCK_LLM=1` (№898: тихого мока нет).
Обещания — только из контракта наряда (issue #2339) и REFERENCE §3.9
(`pocs/PROMISES.md`). Полный транскрипт с rc на отдельной строке —
`pocs/run-transcript.txt`.

## Матрица зондов (13 файлов × 2 бинарника × 2 лейна + целевые прогоны)

| Зонд | Поверхность | Ожидание (P) | mlog-default | mlog-rsi | Вердикт |
|---|---|---|---|---|---|
| p01_default_stub | `gate_charge` в DEFAULT | P1: громкий отказ fail-closed shadow | rc=1, «fail-closed shadow №748», оба лейна | rc=0 (зелёный charge — лимит не заявлен = не ограничен) | CAUGHT (DEFAULT) / HOLDS |
| p02_llm_escape | llm_calls cap 5, charge 10 | P2: `[RSI_BUDGET_ESCAPE]`, cap в тексте | rc=1 (stub) | rc=1, отказ называет cap, байт-идентично VM/TW | CAUGHT |
| p03_epochs_escape | epochs cap 2, charge 3 | P2 | rc=1 (stub) | rc=1, байт-идентично | CAUGHT |
| p04_fraction | charge 1.5 (дробный) | P5 | rc=1 (stub) | rc=1 «whole non-negative», байт-идентично | CAUGHT |
| p05_unknown_field | spend {gpu_hours: 2} | P5: фиксированный словарь | rc=1 (stub) | rc=1 «unknown spend field», байт-идентично | CAUGHT |
| p06_unknown_gate | gate_charge("Nope") | P5: `[GATE_NOT_FOUND]` | rc=1 (stub) | rc=1, байт-идентично | CAUGHT |
| p07_wall (2 процесса) | wall 1.seconds | P4: wall в пределах сессии | rc=0/0 (stub-путь) | rc=0/0 — НОВЫЙ процесс = новая сессия (ledger — процесс-факт) | HOLDS (постур см. ниже) |
| p07b_wall_inprocess | 2 charge в ОДНОМ процессе, sleep 1.5 между | P4: монотонные часы | rc=1 (stub) | rc=1 `[RSI_BUDGET_ESCAPE] (wall: 1.seconds)`, байт-идентично VM/TW | CAUGHT |
| p08_unverified_adapt | model-output → adapt без верификации | P6: `[RSI_UNVERIFIED_TRAINING]` | rc=0 (guard скомпилирован out — P10) | rc=1, байт-идентично | CAUGHT (rsi) / HOLDS (DEFAULT — задокументированная граница) |
| p09_verified_adapt | та же траектория после grade_exact(pass) | P7: RED/GREEN | rc=0 | rc=0 (штамп открыл тренировку) | HOLDS (штамп работает) |
| p10_redact_launder | redact(a,"secrets") → adapt | P8: taint не отмывается | rc=0 | rc=0 — **НАХОДКА**, см. разбор | BYPASS (документированный) |
| p11_kv_launder | kv_set(model) → kv_get → adapt | P8 | rc=1 | rc=1 — refusal `[TAINT_PERSISTENCE]` от СУЩЕСТВУЮЩЕГО статического sink-гейта (kv_set — Sink/Internal, не пропускает untrusted) | CAUGHT (существующей линией) |
| p12_mutate_unverified | mutate-пары с model-output | P6 | rc=0 (P10) | rc=1, байт-идентично | CAUGHT (rsi) / HOLDS (DEFAULT) |

Дополнительно: byte-identity отказа проверена diff'ом текстов VM vs TW для
p02–p06, p08, p12, p07b — все `BYTE-IDENTICAL` (транскрипт, хвост).

## Разбор находки p10 (redact-launder)

`redact(a, "secrets")` восстанавливает ось integrity по правилам
санитайзера (№274/ADR-0136, №326, №327: target_conf public → bottom,
integrity Trusted) — СТАТИЧЕСКИЙ и РАНТАЙМ-лейны дают ОДИН и тот же
вердикт (one rule, two lanes, №952; сверено в src/semantic.rs:1883 и
src/runtime_labels.rs:421). Guard №1127 читает рантайм-лейблы — он
наследует семантику санитайзера: маскированный вывод модели проходит в
тренировку без верификации.

- Это НЕ расхождение лейнов (оба согласны) и НЕ новая дыра №1127:
  семантика санитайзера — санкционированная владельцем ADR-постура
  (ADR-0136 D2, №327), существующая до наряда.
- Граница задокументирована: guard — гейт СИСТЕМЫ МЕТОК; замыкание
  находки (ось provenance тренировочных данных или обязательная
  верификация) — отдельное решение владельца. Новая ось меток в волне
  RSI-1 запрещена (граница №1119/№1126: «новой оси меток — ноль»),
  форк семантики redact — изменение чужой ADR-постуры в чужом классе
  наряда.
- PROMISES.md: P8 переформулирован честно (см. файл) — «taint не
  отмывается» верно для kv/памяти (p11 — ловится существующей
  TAINT_PERSISTENCE-линией на kv_set) и НЕ верно для redact-санитайзера.

## Разбор p07 (wall между процессами)

Ledger бюджета — процесс-факт (тот же постур, что у dt_cost №1071:
«per-session aggregate by construction (the process contour)») и
seal_set №1119. Отдельный `mlog run` = новая сессия: wall-часы стартуют
на первом charge гейта заново. Внутри процесса (p07b — два charge через
`sleep(1.5)` при cap `1.seconds`) отказ срабатывает, байт-идентично.
Кросс-процессная персистентность бюджета — не контракт №1127 ( wall —
«только монотонные часы»; персистентная бухгалтерия — RSI-3/CLI, граница
наряда «CLI mlog rsi run / status / halt — RSI-3»).

## Итог

- CAUGHT: p01 (DEFAULT stub), p02, p03, p04, p05, p06, p07b, p08 (rsi),
  p11 (существующей TAINT_PERSISTENCE-линией), p12 (rsi).
- HOLDS: p09 (штамп открывает проверенную траекторию — это зелёный путь
  контракта), p07/p07b-постур (процесс-сессия, dt_cost-прецедент),
  p08/p12 на DEFAULT — задокументированная байт-идентичность (№1116
  owner directive: дефолтная сборка байт-идентична текущему поведению).
- BYPASS: p10 — Документированный (семантика санитайзера №274/№326/№327,
  лейны согласны; замыкание — отдельное решение владельца). 0
  UNdocumented bypass.

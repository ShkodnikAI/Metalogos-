# PROMISES — наряд №1127 (governor петли улучшения), пасс red-team 2026-12-19

Обещания берём ТОЛЬКО из README/контракта наряда (issue #2339) и REFERENCE §3.9.
Никаких обещаний из рекламных строк. Каждое обещание — проверяемый зонд.

- P1 (fail-closed, №748): в DEFAULT-сборке `gate_charge` громко отказывает —
  «fail-closed shadow», байт-идентично на TW и VM; тихого прохода нет.
- P2 (бюджет): превышение любого заявленного лимита gate-блока
  (llm_calls / epochs / wall) отказывает `[RSI_BUDGET_ESCAPE]`; отказ байт-идентичен
  на обоих лейнах; в тексте отказа нет показаний часов.
- P3 (fail-closed списание): отказавший (пересекающий лимит) charge НЕ записывается —
  ни в ledger, ни в dt_cost (no event).
- P4 (wall = монотонные часы): wall-лимит проверяется монотонными часами, старт — первый
  charge гейта; в тексте отказа нет значения elapsed.
- P5 (неизвестное/нечислalное): незаявленный gate, неизвестное поле spend, дробный или
  отрицательный charge — громкий отказ.
- P6 (unverified-training): self-generated (model-output taint) данные без проходной
  верификации НЕ попадают в `adapt add_example` / mutate-пары —
  `[RSI_UNVERIFIED_TRAINING]`, байт-идентично на обоих лейнах.
- P7 (верификация-штамп): после проходного `grade_exact` та же траектория проходит
  тренировочную запись (RED/GREEN).
- P8 (taint не отмывается — уточнено по факту пасса): kv/память НЕ отмывают
  model-output taint — kv_set вообще отказывает существующим
  TAINT_PERSISTENCE-гейтом (Sink/Internal); redact-САНITALAЙЗЕР по своей
  санкционированной семантике (№274/№326/№327, one rule two lanes)
  восстанавливает integrity — его вывод guard НЕ ловит (документированная
  граница, см. report.md p10; замыкание — отдельное решение владельца).
- P9 (mock ≠ evidence): mock-ответ (METALOGOS_MOCK_LLM=1) — это model-output taint;
  без верификации в тренировку не попадает (ADR-0112: mock-прогон не evidence).
- P10 (DEFAULT byte-identity): в DEFAULT-сборке training-guard инерт (feature off) —
  поведение байт-идентично pre-№1127; это ЗАДОКУМЕНТИРОВАННАЯ граница (№1116
  owner directive), не bypass.

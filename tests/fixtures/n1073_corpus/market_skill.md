# market_skill

## Description

The market-analysis playbook: gather the price movements, compare the
periods, and summarise the trend with the confidence note.

## For the agent

- Assumptions: the price data are already in hand (no network).
- Inputs: the periods list. Outputs: the trend summary with the
  confidence note (three grades).
- Failure modes: the loud refusal on fewer than two periods — no
  extrapolation (ADR-0198); the coded errors ride ADR-0169.
  Side-effects: none — the unit only reads the passed data.

## Body

Align the periods, compute the between-period changes, take the
weighted sign as the trend, grade the confidence by data completeness.

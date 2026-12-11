# market_skill

## Description

The market-analysis playbook: gather the price movements, compare the
periods, and summarise the trend with the confidence note. A
conditional tier-2 unit — loaded by the «рынок»/«актив»/«товар»
triggers of the skill_index declaration.

## For the agent

- Assumptions: the price data are already available to the agent (the
  unit never reaches the network — see side effects below).
- Inputs: the periods with prices (List<Struct>, the period/price
  fields).
- Outputs: the trend summary with the confidence note (String); the
  confidence has three grades: low / medium / high.
- Failure modes: fewer than two periods or sparse data is the loud
  refusal with the gaps listed — extrapolation is forbidden
  (ADR-0198); the codes ride the ADR-0169 dictionary. Side effects:
  none — the unit only reads the data it was passed.

## Body

The analysis steps: (1) align the periods on the calendar; (2) compute
the change between the neighbouring periods; (3) the trend is the sign
of the weighted sum of the changes; (4) the confidence: high — the
data are complete and every pair agrees, medium — there are gaps, low
— the gaps exceed half; (5) return the summary as one sentence with
the confidence in brackets.

# Quant Research Desk

A model-agnostic agent skill for running a disciplined quantitative strategy
research desk: overnight idea generation, one-sentence rules, cost-aware
backtests, a trials ledger that fights overfitting, an independent verifier,
paper trading, and a code-enforced risk wall. Research and paper trading
only — it never places live orders and never touches live API keys.

## 中文简介

量化交易研究台：一套模型无关的 Agent 技能，把策略研究做成流水线——
夜里列候选定价偏差、收成一条可测规则、含成本回测、试验台账防过拟合、
独立核查员重跑验证、纸面交易、代码风控墙。只做研究与纸面交易，
不下实盘单、不碰实盘密钥；真钱上不上、多少，只能由人签字。

## Features

- **Three iron rules** — every number must come from a data file; live keys
  never enter the research workspace; the agent researches, code trades
  (no AI calls on the execution path).
- **Eight-step research loop** — data pipeline with explicit missing-bar
  reporting, overnight inefficiency scan by family (forced flows / slow
  reactions / microstructure / volatility), one-sentence testable rules,
  70/30 train/test split with the last 30% untouched, `shift(1)` signals
  to prevent look-ahead, and per-side transaction costs on every fill.
- **Trials ledger anti-overfitting** — every tested idea is logged to
  `reports/trials.csv`, failures included. Pass bar: t-stat > 3.0 and at
  least 100 trades, rising with the cumulative trial count (pure-noise
  best t-stat grows from ~1.54 at 10 trials to ~3.85 at 10,000).
- **Independent verifier** — a read-only reviewer re-runs every backtest and
  rejects results off by more than 1%, look-ahead signals, missing costs,
  or rules tuned on the held-out slice. Verdicts cite file and line.
- **Risk wall in code** — max 0.5% account risk per trade, volatility-target
  sizing, quarter-Kelly cap, and hard circuit breakers (daily loss, stale
  heartbeat, drawdown multiple, spread blow-out).
- **Promotion ladder** — backtest → untouched 30% → 30 days paper →
  10% live size → full size; a human signs every rung.
- **Optional low-latency sketch** — a Rust order-flow-imbalance (OFI) signal
  and pre-trade risk gate template for when milliseconds actually matter.
- **Post-mortem discipline** — every research round ends with what was
  wrong, the evidence, and what changes next.

## Install / Usage

This is an agent skill (a `SKILL.md` playbook plus templates), not a
standalone trading bot.

1. Copy `SKILL.md` into your agent's skills directory, or point your agent
   at this repository and ask it to follow `SKILL.md`.
2. Create a project workspace and copy in the templates:

   ```
   trading-desk/<project>/
     AGENTS.md            <- templates/desk-AGENTS.md
     prompts/night.md     <- templates/night-research.md
     reports/trials.csv   <- templates/trials.csv
     backtests/run.py     <- scripts/backtest.py
     data/  research/  paper/  risk/
   ```

3. Run the bundled backtester on any CSV with a `close` column:

   ```bash
   pip install numpy pandas
   python3 scripts/backtest.py data.csv
   ```

   It applies the example rule (close above its 50-bar mean), charges
   10 bps per side by default, and prints a PASS/REJECT verdict for the
   70% train and 30% test slices. Edit the `rule()` function to test your
   own one-sentence rule — and log every attempt in the trials ledger.

## Repository structure

```
.
├── SKILL.md                  # the full research-desk playbook
├── scripts/
│   └── backtest.py           # cost-aware 70/30 backtester with t-stat verdict
├── templates/
│   ├── desk-AGENTS.md        # desk rules to copy into a project
│   ├── night-research.md     # overnight research prompt
│   ├── verifier.md           # independent verifier prompt
│   ├── trials.csv            # trials-ledger header
│   └── ofi-risk-gate.rs      # Rust OFI signal + pre-trade risk gate sketch
├── LICENSE
└── .gitignore
```

## Roadmap

- Deflated Sharpe Ratio and Probability of Backtest Overfitting helpers
  alongside the t-stat bar.
- A locked final-period convention (most recent months opened exactly once)
  as an alternative to the 70/30 split.
- Example end-to-end research round with public data and a filled ledger.
- Paper-trading log format and a daily verdict-table generator.

## Contributing

Issues and pull requests are welcome. Please keep the safety posture intact:
research and paper trading only, no live-order code paths, no credential
handling. New strategy examples must include their trials-ledger rows —
failures included.

## License

MIT — see [LICENSE](LICENSE).

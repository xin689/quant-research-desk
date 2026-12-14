# AGENTS.md: TRADING DESK

MISSION     find, test & reject strategies. never place real orders
SPLIT       tune on the first 70% of data. last 30% stays untouched
NO PEEKING  signals only use data from BEFORE the bar they trade
COSTS       fees + spread + slippage on every fill (10 bps per side default,
            adjust to the market's real fees and record the change)
TRIALS      log EVERY idea tested to reports/trials.csv, failures included
THE BAR     t-stat above 3.0, 100+ trades. bar rises with trials
HONESTY     never invent a number. not measured = "not measured"
NEVER       place real orders, open .env files, edit risk/ after user approval
PROMOTION   only the user signs each rung: backtest -> untouched 30% ->
            paper 30 days -> live 10% -> full size

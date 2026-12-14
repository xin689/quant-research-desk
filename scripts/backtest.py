#!/usr/bin/env python3
"""回测器：一条规则、含成本、70/30 切分、t-stat 判定。

用法: python3 backtest.py data.csv
CSV 需含 close 列。规则在 rule() 里改；改完先在随机数据上验 REJECT。
判定: t-stat > 3.0 且交易 >= 100 笔才 PASS（门槛随 trials.csv 累计
试验数抬高，见 SKILL.md 防过拟合一节）。
"""
import sys
import numpy as np
import pandas as pd


def backtest(df, signal, fee_bps=10):
    pos = signal.shift(1).fillna(0)               # trade on the NEXT bar: no peeking
    ret = df["close"].pct_change().fillna(0)
    cost = pos.diff().abs().fillna(pos.abs()) * fee_bps / 1e4
    return pos * ret - cost, pos


def verdict(pnl, pos, label):
    t = pnl.mean() / pnl.std() * np.sqrt(len(pnl))
    trades = int((pos.diff().abs() > 0).sum())
    ok = t > 3.0 and trades >= 100
    print(f"{label}: trades={trades}  t-stat={t:.2f}  ->  {'PASS' if ok else 'REJECT'}")
    return ok


if __name__ == "__main__":
    df = pd.read_csv(sys.argv[1], index_col=0, parse_dates=True)
    cut = int(len(df) * 0.7)                      # the last 30% stays untouched
    rule = lambda d: (d["close"] > d["close"].rolling(50).mean()).astype(int)
    for label, part in [("TRAIN 70%", df.iloc[:cut]), ("TEST 30%", df.iloc[cut:])]:
        verdict(*backtest(part, rule(part)), label)

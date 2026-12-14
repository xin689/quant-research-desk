// 低延迟引擎骨架参考（需要时才建，先 testnet）
// websocket -> order book -> OFI -> risk gate -> order gateway
// 热路径零 AI 调用、零内存分配；测 p50/p99 不测平均。

#[derive(Clone, Copy)]
pub struct Top { pub bid_px: f64, pub bid_sz: f64, pub ask_px: f64, pub ask_sz: f64 }

// Order flow imbalance between two top-of-book updates
// (Cont, Kukanov & Stoikov, 2014)
pub fn ofi(prev: &Top, now: &Top) -> f64 {
    let bid = (if now.bid_px >= prev.bid_px { now.bid_sz } else { 0.0 })
            - (if now.bid_px <= prev.bid_px { prev.bid_sz } else { 0.0 });
    let ask = (if now.ask_px <= prev.ask_px { now.ask_sz } else { 0.0 })
            - (if now.ask_px >= prev.ask_px { prev.ask_sz } else { 0.0 });
    bid - ask
}

#[derive(Debug, PartialEq)]
pub enum Verdict { Ok, DailyLoss, OrderTooLarge, GrossLimit }

pub struct Limits { pub max_order: f64, pub max_gross: f64, pub max_daily_loss: f64 }

// The hot-path risk gate: no AI, no allocation, no network.
// 单笔风险 <= 账户 0.5%、日亏 2% 熔断等参数由用户批准后锁进 risk/。
pub fn pre_trade(qty: f64, px: f64, gross: f64, pnl_today: f64, l: &Limits) -> Verdict {
    let notional = qty.abs() * px;
    if pnl_today <= -l.max_daily_loss { return Verdict::DailyLoss; }
    if notional > l.max_order { return Verdict::OrderTooLarge; }
    if gross + notional > l.max_gross { return Verdict::GrossLimit; }
    Verdict::Ok
}

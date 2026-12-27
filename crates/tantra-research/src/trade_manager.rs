//! Stateful trade lifecycle manager and canonical [`TradePlanSpec`] presets.
//!
//! [`TradeManager`] tracks an active [`TradePlan`] bar-by-bar (`on_bar`) and
//! at session closes (`on_session_close`), emitting deterministic
//! [`TradeAction`]s with stop-first intrabar precedence and monotone trailing
//! stops. Zero-I/O, `Decimal`-only, WASM-clean.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use tantra_core::Bar;
use tantra_core::levels::LevelId;
use tantra_core::order::OrderSide;
use tantra_core::signal::Timeframe;
use tantra_core::sizing::SizingMethod;
use tantra_core::types::{Price, Quantity};

use crate::trade_plan::{
    BreakevenTrigger, EntryRule, MaKind, PlanError, SizingSpec, StopRule, TargetLadder, TargetLeg,
    TargetTrigger, TimeStop, TradePlan, TradePlanSpec, TrailRule, TrailSpec,
};

/// Return the canonical preset identifiers in alphabetical order.
#[must_use]
pub fn list_presets() -> Vec<&'static str> {
    vec!["atr_swing", "ee_plus", "pattern_breakout", "qullamaggie"]
}

/// Return the canonical [`TradePlanSpec`] for a named preset.
///
/// # Errors
/// Returns [`PlanError::MissingInput`] if `name` is not a recognized preset.
pub fn preset_spec(name: &str) -> Result<TradePlanSpec, PlanError> {
    let fixed_one_pct = SizingSpec {
        method: SizingMethod::FixedFractional {
            risk_pct: Decimal::new(1, 2),
        },
        max_weight_pct: None,
        max_adv_pct: None,
    };
    let one_third = Decimal::ONE / Decimal::from(3);

    match name {
        "qullamaggie" => Ok(TradePlanSpec::new(
            "qullamaggie",
            1,
            EntryRule::OpeningRangeBreak { minutes: 5 },
            StopRule::DayExtreme,
            TrailSpec {
                rule: TrailRule::CloseMa {
                    kind: MaKind::Sma,
                    period: 10,
                },
                activation_after_r: Decimal::ZERO,
                breakeven_after: Some(BreakevenTrigger::AfterFirstTarget),
                time_stop: None,
            },
            TargetLadder {
                legs: vec![TargetLeg {
                    trigger: TargetTrigger::AfterSessions(4),
                    fraction: one_third,
                }],
                runner: true,
            },
            fixed_one_pct,
        )),
        "ee_plus" => Ok(TradePlanSpec::new(
            "ee_plus",
            1,
            EntryRule::Market,
            StopRule::LevelBand {
                band_id: LevelId(0),
                buffer_atr: Decimal::new(25, 2),
            },
            TrailSpec {
                rule: TrailRule::Atr { mult: Decimal::ONE },
                activation_after_r: Decimal::from(2),
                breakeven_after: Some(BreakevenTrigger::AtR(Decimal::ONE)),
                time_stop: Some(TimeStop {
                    bars: 6,
                    min_progress_r: Decimal::new(5, 1),
                    timeframe: Timeframe::D1,
                }),
            },
            TargetLadder {
                legs: vec![TargetLeg {
                    trigger: TargetTrigger::AtR(Decimal::from(3)),
                    fraction: Decimal::new(5, 1),
                }],
                runner: true,
            },
            fixed_one_pct,
        )),
        "atr_swing" => Ok(TradePlanSpec::new(
            "atr_swing",
            1,
            EntryRule::Market,
            StopRule::AtrMultiple {
                mult: Decimal::from(2),
            },
            TrailSpec {
                rule: TrailRule::Chandelier {
                    period: 22,
                    mult: Decimal::from(3),
                },
                activation_after_r: Decimal::ONE,
                breakeven_after: Some(BreakevenTrigger::AfterFirstTarget),
                time_stop: None,
            },
            TargetLadder {
                legs: vec![
                    TargetLeg {
                        trigger: TargetTrigger::AtR(Decimal::from(2)),
                        fraction: one_third,
                    },
                    TargetLeg {
                        trigger: TargetTrigger::AtR(Decimal::from(3)),
                        fraction: one_third,
                    },
                ],
                runner: true,
            },
            fixed_one_pct,
        )),
        "pattern_breakout" => Ok(TradePlanSpec::new(
            "pattern_breakout",
            1,
            EntryRule::PatternBreakout { buffer_ticks: 1 },
            StopRule::PatternInvalidation { buffer_atr: None },
            TrailSpec {
                rule: TrailRule::Chandelier {
                    period: 22,
                    mult: Decimal::from(3),
                },
                activation_after_r: Decimal::ONE,
                breakeven_after: Some(BreakevenTrigger::AfterFirstTarget),
                time_stop: None,
            },
            TargetLadder {
                legs: vec![TargetLeg {
                    trigger: TargetTrigger::MeasuredMove {
                        fraction_of_height: Decimal::ONE,
                        fallback: Some(Box::new(TargetTrigger::AtR(Decimal::from(2)))),
                    },
                    fraction: Decimal::new(5, 1),
                }],
                runner: true,
            },
            fixed_one_pct,
        )),
        _ => Err(PlanError::MissingInput("preset")),
    }
}

/// Action emitted by [`TradeManager`] on bar or session-close updates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum TradeAction {
    /// Tighten the protective stop to `new_stop`.
    MoveStop {
        /// Updated stop price.
        new_stop: Price,
        /// Human-readable reason for the stop adjustment.
        reason: String,
    },
    /// Scale out `quantity` units at `price`.
    PartialExit {
        /// Quantity to exit.
        quantity: Quantity,
        /// Optional limit/trigger price for the partial exit.
        price: Option<Price>,
        /// Human-readable reason for the partial exit.
        reason: String,
    },
    /// Close the entire remaining position.
    ExitAll {
        /// Optional trigger price (e.g. stop price); `None` for market/close exits.
        price: Option<Price>,
        /// Human-readable reason for exiting.
        reason: String,
    },
}

/// Indicator snapshot supplied alongside a [`Bar`] to [`TradeManager`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarSnapshot {
    /// Current Average True Range value, if available.
    pub atr: Option<Decimal>,
    /// Current moving-average value for close-based exits, if available.
    pub ma_value: Option<Decimal>,
    /// Precomputed Chandelier stop price, if available.
    pub chandelier_stop: Option<Price>,
}

/// Stateful, deterministic lifecycle manager for an executed [`TradePlan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeManager {
    plan: TradePlan,
    active: bool,
    entry_price: Price,
    initial_stop: Price,
    current_stop: Price,
    one_r: Decimal,
    remaining_qty: Quantity,
    tick_size: Decimal,
    bars_held: u32,
    highest_high: Decimal,
    lowest_low: Decimal,
    fired_legs: Vec<bool>,
    closed: bool,
}

impl TradeManager {
    /// Create a new [`TradeManager`] from a [`TradePlan`].
    ///
    /// Remains inactive until [`Self::on_entry_fill`] is called.
    #[must_use]
    pub fn new(plan: TradePlan) -> Self {
        let fired_legs = vec![false; plan.targets.len()];
        let entry_val = plan.entry.value();
        Self {
            active: false,
            entry_price: plan.entry,
            initial_stop: plan.initial_stop,
            current_stop: plan.initial_stop,
            one_r: plan.risk_per_unit,
            remaining_qty: plan.quantity,
            tick_size: Decimal::new(1, 2),
            bars_held: 0,
            highest_high: entry_val,
            lowest_low: entry_val,
            fired_legs,
            closed: false,
            plan,
        }
    }

    /// Override the tick size used for conservative stop/target snapping.
    #[must_use]
    pub fn with_tick_size(mut self, tick_size: Decimal) -> Self {
        if tick_size > Decimal::ZERO {
            self.tick_size = tick_size;
        }
        self
    }

    /// Remaining open quantity.
    #[must_use]
    pub fn remaining_qty(&self) -> Quantity {
        self.remaining_qty
    }

    /// Current protective stop price.
    #[must_use]
    pub fn current_stop(&self) -> Price {
        self.current_stop
    }

    /// Whether the trade has been closed.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Anchor the trade to the actual entry fill price and quantity.
    pub fn on_entry_fill(&mut self, fill_price: Price, fill_qty: Quantity, _ts: DateTime<Utc>) {
        self.entry_price = fill_price;
        self.one_r = (fill_price.value() - self.initial_stop.value())
            .abs()
            .max(self.tick_size);
        self.remaining_qty = fill_qty;
        self.active = true;
        self.highest_high = fill_price.value();
        self.lowest_low = fill_price.value();

        // Re-anchor R-multiple targets and scale quantities if fill differs from plan.
        let orig_qty = self.plan.quantity.value();
        let side = self.plan.side;
        for target in &mut self.plan.targets {
            if let Some(r) = parse_r_target(&target.reason) {
                let raw_price = match side {
                    OrderSide::Buy => fill_price.value() + r * self.one_r,
                    OrderSide::Sell => fill_price.value() - r * self.one_r,
                };
                target.price = Price::new(snap_stop_conservative(raw_price, self.tick_size, side));
            }
            if orig_qty > Decimal::ZERO && fill_qty.value() != orig_qty {
                let ratio = target.qty.value() / orig_qty;
                target.qty = Quantity::new((fill_qty.value() * ratio).floor().max(Decimal::ZERO));
            }
        }
    }

    /// Process an intrabar update. Stop loss is evaluated first (conservative
    /// stop-first intrabar precedence), followed by target legs, breakeven, and
    /// monotone trailing-stop rules.
    pub fn on_bar(&mut self, bar: &Bar, snapshot: &BarSnapshot) -> Vec<TradeAction> {
        if !self.active || self.closed {
            return Vec::new();
        }

        let side = self.plan.side;

        // 1. Stop-first intrabar check.
        let stopped = match side {
            OrderSide::Buy => bar.low.value() <= self.current_stop.value(),
            OrderSide::Sell => bar.high.value() >= self.current_stop.value(),
        };
        if stopped {
            self.closed = true;
            self.remaining_qty = Quantity::ZERO;
            return vec![TradeAction::ExitAll {
                price: Some(self.current_stop),
                reason: "stop_loss".to_string(),
            }];
        }

        // 2. Update running extremes.
        self.highest_high = self.highest_high.max(bar.high.value());
        self.lowest_low = self.lowest_low.min(bar.low.value());

        let mut actions = Vec::new();

        // 3. Check unfired target ladder legs.
        for (idx, target) in self.plan.targets.iter().enumerate() {
            if self.fired_legs.get(idx).copied().unwrap_or(true) {
                continue;
            }
            let hit = match side {
                OrderSide::Buy => bar.high.value() >= target.price.value(),
                OrderSide::Sell => bar.low.value() <= target.price.value(),
            };
            if hit {
                self.fired_legs[idx] = true;
                let exit_qty = Quantity::new(target.qty.value().min(self.remaining_qty.value()));
                if exit_qty.value() > Decimal::ZERO {
                    self.remaining_qty = Quantity::new(
                        (self.remaining_qty.value() - exit_qty.value()).max(Decimal::ZERO),
                    );
                    actions.push(TradeAction::PartialExit {
                        quantity: exit_qty,
                        price: Some(target.price),
                        reason: target.reason.clone(),
                    });
                }
                if self.remaining_qty.value() == Decimal::ZERO {
                    self.closed = true;
                    return actions;
                }
            }
        }

        let favorable_r = self.favorable_r_multiple();

        // 4. Breakeven trigger (monotone: never loosens).
        if let Some(trigger) = self.plan.trail.breakeven_after {
            let triggered = match trigger {
                BreakevenTrigger::AtR(r) => favorable_r >= r,
                BreakevenTrigger::AfterFirstTarget => {
                    self.fired_legs.first().copied().unwrap_or(false)
                }
                BreakevenTrigger::AfterSessions(n) => self.bars_held >= n,
            };
            if triggered && is_strictly_tighter(self.entry_price, self.current_stop, side) {
                self.current_stop = self.entry_price;
                actions.push(TradeAction::MoveStop {
                    new_stop: self.entry_price,
                    reason: "breakeven".to_string(),
                });
            }
        }

        // 5. Trailing stop evaluation (monotone: never loosens).
        if favorable_r >= self.plan.trail.activation_after_r
            && let Some((candidate_raw, reason)) = self.trail_candidate(snapshot)
        {
            let candidate = Price::new(snap_stop_conservative(candidate_raw, self.tick_size, side));
            if is_strictly_tighter(candidate, self.current_stop, side) {
                self.current_stop = candidate;
                actions.push(TradeAction::MoveStop {
                    new_stop: candidate,
                    reason,
                });
            }
        }

        actions
    }

    /// Process a session-close update: increments `bars_held`, checks
    /// close-based MA exits, time stops, and session-based breakeven triggers.
    pub fn on_session_close(
        &mut self,
        _tf: Timeframe,
        bar: &Bar,
        snapshot: &BarSnapshot,
    ) -> Vec<TradeAction> {
        if !self.active || self.closed {
            return Vec::new();
        }

        self.bars_held += 1;
        let side = self.plan.side;

        // 1. Close-based MA exit.
        if matches!(self.plan.trail.rule, TrailRule::CloseMa { .. })
            && let Some(ma) = snapshot.ma_value
        {
            let exit = match side {
                OrderSide::Buy => bar.close.value() < ma,
                OrderSide::Sell => bar.close.value() > ma,
            };
            if exit {
                self.closed = true;
                self.remaining_qty = Quantity::ZERO;
                let reason = match side {
                    OrderSide::Buy => "close_below_ma",
                    OrderSide::Sell => "close_above_ma",
                };
                return vec![TradeAction::ExitAll {
                    price: None,
                    reason: reason.to_string(),
                }];
            }
        }

        // 2. Time stop check.
        if let Some(ts) = self.plan.trail.time_stop {
            let close_r = if self.one_r > Decimal::ZERO {
                match side {
                    OrderSide::Buy => (bar.close.value() - self.entry_price.value()) / self.one_r,
                    OrderSide::Sell => (self.entry_price.value() - bar.close.value()) / self.one_r,
                }
            } else {
                Decimal::ZERO
            };
            if self.bars_held >= ts.bars && close_r < ts.min_progress_r {
                self.closed = true;
                self.remaining_qty = Quantity::ZERO;
                return vec![TradeAction::ExitAll {
                    price: None,
                    reason: "time_stop".to_string(),
                }];
            }
        }

        // 3. Session-count breakeven trigger.
        if let Some(BreakevenTrigger::AfterSessions(n)) = self.plan.trail.breakeven_after
            && self.bars_held >= n
            && is_strictly_tighter(self.entry_price, self.current_stop, side)
        {
            self.current_stop = self.entry_price;
            return vec![TradeAction::MoveStop {
                new_stop: self.entry_price,
                reason: "breakeven_sessions".to_string(),
            }];
        }

        Vec::new()
    }

    fn favorable_r_multiple(&self) -> Decimal {
        if self.one_r <= Decimal::ZERO {
            return Decimal::ZERO;
        }
        match self.plan.side {
            OrderSide::Buy => (self.highest_high - self.entry_price.value()) / self.one_r,
            OrderSide::Sell => (self.entry_price.value() - self.lowest_low) / self.one_r,
        }
    }

    fn trail_candidate(&self, snapshot: &BarSnapshot) -> Option<(Decimal, String)> {
        let side = self.plan.side;
        match &self.plan.trail.rule {
            TrailRule::Atr { mult } => {
                let atr = snapshot.atr?;
                let raw = match side {
                    OrderSide::Buy => self.highest_high - *mult * atr,
                    OrderSide::Sell => self.lowest_low + *mult * atr,
                };
                Some((raw, "atr_trail".to_string()))
            }
            TrailRule::Chandelier { mult, .. } => {
                if let Some(ch_stop) = snapshot.chandelier_stop {
                    Some((ch_stop.value(), "chandelier_trail".to_string()))
                } else {
                    let atr = snapshot.atr?;
                    let raw = match side {
                        OrderSide::Buy => self.highest_high - *mult * atr,
                        OrderSide::Sell => self.lowest_low + *mult * atr,
                    };
                    Some((raw, "chandelier_trail".to_string()))
                }
            }
            TrailRule::Percent(pct) => {
                let raw = match side {
                    OrderSide::Buy => self.highest_high * (Decimal::ONE - *pct),
                    OrderSide::Sell => self.lowest_low * (Decimal::ONE + *pct),
                };
                Some((raw, "percent_trail".to_string()))
            }
            TrailRule::Off | TrailRule::Swing | TrailRule::CloseMa { .. } => None,
        }
    }
}

fn is_strictly_tighter(candidate: Price, current: Price, side: OrderSide) -> bool {
    match side {
        OrderSide::Buy => candidate.value() > current.value(),
        OrderSide::Sell => candidate.value() < current.value(),
    }
}

fn snap_stop_conservative(price: Decimal, tick: Decimal, side: OrderSide) -> Decimal {
    if tick <= Decimal::ZERO {
        return price.max(Decimal::ZERO);
    }
    let snapped = match side {
        OrderSide::Buy => (price / tick).floor() * tick,
        OrderSide::Sell => (price / tick).ceil() * tick,
    };
    snapped.max(Decimal::ZERO)
}

fn parse_r_target(reason: &str) -> Option<Decimal> {
    let trimmed = reason.strip_prefix("target at ")?.strip_suffix('R')?;
    trimmed.parse::<Decimal>().ok()
}

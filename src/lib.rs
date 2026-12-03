//! Synthetic water-policy model. All quantities are abstract integer units.
pub const CITIZENS: usize = 34;
pub const DAILY_NEED: u32 = 2;
pub const MAX_DAYS: u32 = 366;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Ration,
    Repair,
    Upstream,
}

impl Policy {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "ration" => Some(Self::Ration),
            "repair" => Some(Self::Repair),
            "upstream" => Some(Self::Upstream),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub day: u32,
    pub policy: Policy,
    pub inflow: u32,
    pub stock_before: u32,
    pub distributed: u32,
    pub stock_after: u32,
    pub unmet: u32,
    pub purifier_before: u32,
    pub purifier_after: u32,
    pub allocations: [u32; CITIZENS],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Village {
    seed: u64,
    day: u32,
    stock: u32,
    purifier: u32,
    unmet_by_citizen: [u32; CITIZENS],
    ledger: Vec<Receipt>,
}

impl Village {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            day: 0,
            stock: 20,
            purifier: 35,
            unmet_by_citizen: [0; CITIZENS],
            ledger: Vec::new(),
        }
    }

    pub fn ledger(&self) -> &[Receipt] {
        &self.ledger
    }

    pub fn unmet_by_citizen(&self) -> &[u32; CITIZENS] {
        &self.unmet_by_citizen
    }

    pub fn step(&mut self, policy: Policy) -> Result<&Receipt, &'static str> {
        if self.day >= MAX_DAYS {
            return Err("day limit reached");
        }
        let before = self.purifier;
        let weather = daily_weather(self.seed, self.day);
        let inflow = match policy {
            Policy::Ration => before + weather,
            Policy::Repair => before.saturating_sub(12) + weather,
            Policy::Upstream => before + weather + 24,
        };
        self.purifier = match policy {
            Policy::Repair => (before + 7).min(68),
            _ => before.saturating_sub(1),
        };
        let stock_before = self.stock;
        let mut available = stock_before + inflow;
        let mut allocations = [0; CITIZENS];
        // One unit per citizen before second units; rotate initial priority daily.
        for _ in 0..DAILY_NEED {
            for offset in 0..CITIZENS {
                let id = (self.day as usize + offset) % CITIZENS;
                if available > 0 {
                    allocations[id] += 1;
                    available -= 1;
                }
            }
        }
        self.stock = available;
        let distributed = allocations.iter().sum::<u32>();
        let unmet = CITIZENS as u32 * DAILY_NEED - distributed;
        for (id, amount) in allocations.iter().enumerate() {
            self.unmet_by_citizen[id] += DAILY_NEED - *amount;
        }
        self.day += 1;
        self.ledger.push(Receipt {
            day: self.day,
            policy,
            inflow,
            stock_before,
            distributed,
            stock_after: self.stock,
            unmet,
            purifier_before: before,
            purifier_after: self.purifier,
            allocations,
        });
        Ok(self.ledger.last().expect("just appended"))
    }
}

// Stateless deterministic mixing: identical weather across policy treatments.
fn daily_weather(seed: u64, day: u32) -> u32 {
    let mut x = seed.wrapping_add((day as u64).wrapping_mul(0x9e3779b97f4a7c15));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    ((x ^ (x >> 31)) % 13) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_replay() {
        let mut a = Village::new(369);
        let mut b = Village::new(369);
        for _ in 0..36 {
            a.step(Policy::Repair).unwrap();
            b.step(Policy::Repair).unwrap();
        }
        assert_eq!(a, b);
    }

    #[test]
    fn accounting_and_burdens() {
        for policy in [Policy::Ration, Policy::Repair, Policy::Upstream] {
            for seed in [0, 369, u64::MAX] {
                let mut v = Village::new(seed);
                for _ in 0..MAX_DAYS {
                    let r = v.step(policy).unwrap();
                    assert_eq!(r.stock_before + r.inflow, r.distributed + r.stock_after);
                    assert_eq!(r.distributed + r.unmet, CITIZENS as u32 * DAILY_NEED);
                    assert_eq!(r.distributed, r.allocations.iter().sum::<u32>());
                    assert!(r.allocations.iter().all(|&a| a <= DAILY_NEED));
                    assert!(r.purifier_after <= 68);
                }
                assert_eq!(
                    v.unmet_by_citizen().iter().sum::<u32>(),
                    v.ledger().iter().map(|r| r.unmet).sum::<u32>()
                );
                let before = v.clone();
                assert!(v.step(policy).is_err());
                assert_eq!(v, before);
            }
        }
    }

    #[test]
    fn policy_tradeoffs() {
        let mut a = Village::new(369);
        let mut b = Village::new(369);
        let mut c = Village::new(369);
        let ration = a.step(Policy::Ration).unwrap();
        let repair = b.step(Policy::Repair).unwrap();
        let upstream = c.step(Policy::Upstream).unwrap();
        assert_eq!(ration.inflow - repair.inflow, 12);
        assert_eq!(upstream.inflow - ration.inflow, 24);
        assert!(repair.purifier_after > ration.purifier_after);
    }

    #[test]
    fn rotating_priority_and_equal_first_pass() {
        let mut v = Village::new(0);
        for _ in 0..100 {
            let r = v.step(Policy::Ration).unwrap();
            if r.distributed >= CITIZENS as u32 {
                assert!(r.allocations.iter().all(|&a| a >= 1));
            } else {
                let first = (r.day as usize - 1) % CITIZENS;
                if r.distributed > 0 {
                    assert_eq!(r.allocations[first], 1);
                }
                assert!(r.allocations.iter().all(|&a| a <= 1));
            }
        }
    }
}

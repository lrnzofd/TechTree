//! Demo rules for points, trees and discounts. Nothing here talks to a server.

pub const POINTS_PER_ITEM: u32 = 5;
// Both rates come from the sample history in the Figma file:
// 2 trees cost 20 points, and 50 points (5 trees) earned a 7.5 PHP discount.
pub const POINTS_PER_TREE: u32 = 10;
pub const CENTAVOS_PER_TREE: u32 = 150;

const MAX_QUANTITY: u32 = 999;

#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub date: String,
    pub lines: Vec<(&'static str, String)>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Wallet {
    pub points: u32,
    pub trees: u32,
    pub centavos: u32,
    pub history: Vec<Entry>,
}

impl Wallet {
    /// Zero balances plus the sample history rows, exactly as drawn in Figma.
    pub fn sample() -> Self {
        let row = |date: &str, lines: &[(&'static str, &str)]| Entry {
            date: date.into(),
            lines: lines.iter().map(|(l, a)| (*l, a.to_string())).collect(),
        };
        Self {
            points: 0,
            trees: 0,
            centavos: 0,
            history: vec![
                row("05/15/2025", &[("Redeem Discount", "-20 PHP")]),
                row("05/04/2025", &[("Earned Points", "+ 30")]),
                row(
                    "04/29/2025",
                    &[("Planted Trees", "+ 2"), ("Deducted Points", "-20")],
                ),
                row(
                    "04/20/2025",
                    &[("Earned Discount", "+ 7.5 PHP"), ("Deducted Points", "-50")],
                ),
                row("04/01/2025", &[("Redeem Discount", "-5 PHP")]),
            ],
        }
    }

    pub fn dispose(&mut self, items: u32, date: String) {
        let earned = items * POINTS_PER_ITEM;
        self.points += earned;
        self.log(date, vec![("Earned Points", format!("+ {earned}"))]);
    }

    pub fn check_plant(&self, trees: u32) -> Result<(), String> {
        let cost = trees * POINTS_PER_TREE;
        if cost > self.points {
            return Err(format!("You need {cost} points. You have {}.", self.points));
        }
        Ok(())
    }

    pub fn plant(&mut self, trees: u32, date: String) -> Result<(), String> {
        self.check_plant(trees)?;
        let (cost, discount) = (trees * POINTS_PER_TREE, trees * CENTAVOS_PER_TREE);
        self.points -= cost;
        self.trees += trees;
        self.centavos += discount;
        self.log(
            date,
            vec![
                ("Planted Trees", format!("+ {trees}")),
                ("Deducted Points", format!("-{cost}")),
                ("Earned Discount", format!("+ {} PHP", php(discount))),
            ],
        );
        Ok(())
    }

    pub fn check_redeem(&self, centavos: u32) -> Result<(), String> {
        if centavos > self.centavos {
            return Err(format!(
                "You only have {} PHP to redeem.",
                php(self.centavos)
            ));
        }
        Ok(())
    }

    pub fn redeem(&mut self, centavos: u32, date: String) -> Result<(), String> {
        self.check_redeem(centavos)?;
        self.centavos -= centavos;
        self.log(
            date,
            vec![("Redeem Discount", format!("-{} PHP", php(centavos)))],
        );
        Ok(())
    }

    fn log(&mut self, date: String, lines: Vec<(&'static str, String)>) {
        self.history.insert(0, Entry { date, lines });
    }
}

pub fn php(centavos: u32) -> String {
    (f64::from(centavos) / 100.0).to_string()
}

pub fn parse_quantity(text: &str) -> Result<u32, String> {
    match text.trim().parse() {
        Ok(n @ 1..=MAX_QUANTITY) => Ok(n),
        _ => Err(format!("Enter a whole number from 1 to {MAX_QUANTITY}.")),
    }
}

pub fn parse_php(text: &str) -> Result<u32, String> {
    match text.trim().parse::<f64>().map(|n| (n * 100.0).round()) {
        // The cast saturates, so a huge amount simply fails the balance check.
        Ok(c) if c >= 1.0 => Ok(c as u32),
        _ => Err("Enter an amount in PHP, like 1.50.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recycle_plant_redeem() {
        let mut w = Wallet::sample();
        w.dispose(4, "d".into());
        assert_eq!(w.points, 20);
        assert!(w.plant(3, "d".into()).is_err());
        w.plant(2, "d".into()).unwrap();
        assert_eq!((w.points, w.trees, w.centavos), (0, 2, 300));
        assert!(w.redeem(301, "d".into()).is_err());
        w.redeem(150, "d".into()).unwrap();
        assert_eq!(w.centavos, 150);
        assert_eq!(w.history.len(), 5 + 3);
        assert_eq!(w.history[0].lines[0].1, "-1.5 PHP");
    }

    #[test]
    fn rejects_bad_input() {
        for bad in ["", "0", "-1", "1.5", "1000", "abc"] {
            assert!(parse_quantity(bad).is_err(), "{bad}");
        }
        for bad in ["", "0", "-1", "0.001", "NaN", "abc"] {
            assert!(parse_php(bad).is_err(), "{bad}");
        }
        assert_eq!(parse_quantity(" 7 "), Ok(7));
        assert_eq!(parse_php("7.5"), Ok(750));
        assert!(
            Wallet::sample()
                .check_redeem(parse_php("inf").unwrap())
                .is_err()
        );
    }
}

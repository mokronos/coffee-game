use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variety {
    Valley,
    Cloud,
    Ember,
}

impl Variety {
    pub const ALL: [Self; 3] = [Self::Valley, Self::Cloud, Self::Ember];

    pub fn name(self) -> &'static str {
        match self {
            Self::Valley => "Valley",
            Self::Cloud => "Cloud",
            Self::Ember => "Ember",
        }
    }

    pub fn notes(self) -> &'static str {
        match self {
            Self::Valley => "Nutty and easygoing. Shines at a medium roast.",
            Self::Cloud => "Floral and bright. Shines at a light roast.",
            Self::Ember => "Cocoa and smoke. Shines at a dark roast.",
        }
    }

    pub fn seed_price(self) -> u32 {
        match self {
            Self::Valley => 6,
            Self::Cloud => 18,
            Self::Ember => 24,
        }
    }

    pub fn value(self) -> f32 {
        match self {
            Self::Valley => 1.0,
            Self::Cloud => 1.4,
            Self::Ember => 1.55,
        }
    }

    pub fn best_roast(self) -> RoastLevel {
        match self {
            Self::Valley => RoastLevel::Medium,
            Self::Cloud => RoastLevel::Light,
            Self::Ember => RoastLevel::Dark,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RoastLevel {
    Light,
    Medium,
    Dark,
}

impl RoastLevel {
    pub const ALL: [Self; 3] = [Self::Light, Self::Medium, Self::Dark];

    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Medium => "medium",
            Self::Dark => "dark",
        }
    }

    /// 1 for the same roast, less for each step away.
    pub fn closeness(self, other: Self) -> f32 {
        [1.0, 0.55, 0.15][(self as i32 - other as i32).unsigned_abs() as usize]
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    Cherry,
    Unripe,
    Washed,
    Green,
    Roasted(RoastLevel),
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Beans {
    pub variety: Variety,
    pub form: Form,
    pub quality: f32,
    pub amount: u32,
}

impl Beans {
    pub fn name(&self) -> String {
        let variety = self.variety.name();
        match self.form {
            Form::Cherry => format!("{variety} cherries"),
            Form::Unripe => format!("{variety} green cherries"),
            Form::Washed => format!("{variety} washed beans"),
            Form::Green => format!("{variety} green beans"),
            Form::Roasted(level) => format!("{variety} {} roast", level.name()),
        }
    }
}

/// Everything in the bags. Beans of the same kind pool together and average their quality.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Pantry(Vec<Beans>);

impl Pantry {
    pub fn iter(&self) -> impl Iterator<Item = &Beans> {
        self.0.iter()
    }

    pub fn add(&mut self, beans: Beans) {
        if beans.amount == 0 {
            return;
        }
        let Some(same) = self.0.iter_mut().find(|b| b.variety == beans.variety && b.form == beans.form) else {
            self.0.push(beans);
            return;
        };
        let total = same.amount + beans.amount;
        same.quality = (same.quality * same.amount as f32 + beans.quality * beans.amount as f32) / total as f32;
        same.amount = total;
    }

    /// Takes up to `most` beans out of one stack.
    pub fn take(&mut self, variety: Variety, form: Form, most: u32) -> Option<Beans> {
        let i = self.0.iter().position(|b| b.variety == variety && b.form == form)?;
        let amount = self.0[i].amount.min(most);
        let taken = Beans { amount, ..self.0[i] };
        self.0[i].amount -= amount;
        if self.0[i].amount == 0 {
            self.0.remove(i);
        }
        Some(taken)
    }

    pub fn stacks(&self, wanted: impl Fn(Form) -> bool) -> Vec<Beans> {
        self.0.iter().filter(|b| wanted(b.form)).copied().collect()
    }

    pub fn count(&self, wanted: impl Fn(Form) -> bool) -> u32 {
        self.0.iter().filter(|b| wanted(b.form)).map(|b| b.amount).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pooling_averages_quality_by_amount() {
        let mut pantry = Pantry::default();
        let beans = |quality, amount| Beans { variety: Variety::Cloud, form: Form::Green, quality, amount };
        pantry.add(beans(1.0, 1));
        pantry.add(beans(0.2, 3));
        let taken = pantry.take(Variety::Cloud, Form::Green, 10).unwrap();
        assert_eq!(taken.amount, 4);
        assert!((taken.quality - 0.4).abs() < 1e-5);
        assert!(pantry.take(Variety::Cloud, Form::Green, 1).is_none());
    }
}

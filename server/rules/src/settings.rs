//! What the owner chose in the Settings dialog, in data/settings.json. setup.sh writes the first one.

use crate::json::Object;
use crate::values::{is_true, number};
use serde_json::{Value, json};

const EDGE: f64 = 30.0; // grams

crate::record! {
    pub struct Settings {
        /// Show what each print cost.
        pub cost: bool = "cost" or false,
        /// For spools without a price of their own.
        pub kg_price: Option<f64> = "kg_price" or None,
        /// A spool with this much left or less gets nervous.
        pub edge_g: f64 = "edge_g" or EDGE,
        /// Guests get no usage figures.
        pub hide_usage: bool = "hide_usage" or false,
        /// Look for a new release once a day.
        pub check_updates: bool = "check_updates" or true,
        /// The page may move a project's folder to another group.
        pub move_projects: bool = "move_projects" or false,
    }
}

impl Settings {
    /// What the page gets. A number that somebody wrote into the file by hand may make no sense.
    pub fn view(&self) -> Value {
        json!({
            "cost": self.cost,
            "kg_price": self.kg_price.and_then(sensible),
            "edge_g": self.edge(),
            "hide_usage": self.hide_usage,
            "check_updates": self.check_updates,
            "move_projects": self.move_projects,
        })
    }

    pub fn edge(&self) -> f64 {
        sensible(self.edge_g).unwrap_or(EDGE).max(0.0)
    }

    /// Takes over what the dialog sent, or nothing of it if something is wrong.
    pub fn edit(&mut self, body: &Object) -> Result<(), String> {
        let mut new = self.clone();
        (new.kg_price, new.edge_g) = (self.kg_price.and_then(sensible), self.edge());
        if let Some(cost) = body.get("cost") {
            new.cost = is_true(Some(cost));
        }
        if let Some(given) = body.get("kg_price") {
            new.kg_price = number(Some(given));
            let is_empty = given.is_null() || given == "";
            if !is_empty && !new.kg_price.is_some_and(|price| (0.0..=99999.0).contains(&price)) {
                return Err("The price needs to be a positive number".to_owned());
            }
        }
        if let Some(hide) = body.get("hide_usage") {
            new.hide_usage = is_true(Some(hide));
        }
        if let Some(check) = body.get("check_updates") {
            new.check_updates = is_true(Some(check));
        }
        if let Some(on) = body.get("move_projects") {
            new.move_projects = is_true(Some(on));
        }
        if let Some(edge) = body.get("edge_g") {
            new.edge_g =
                number(Some(edge)).filter(|edge| (0.0..=10000.0).contains(edge)).ok_or("Enter a weight in grams")?;
        }
        *self = new;
        Ok(())
    }
}

fn sensible(value: f64) -> Option<f64> {
    number(Some(&value.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from(saved: Value) -> Settings {
        Settings::read(saved.as_object().cloned().unwrap_or_default(), "", &mut Vec::new())
    }

    fn edit(settings: &mut Settings, body: Value) -> Result<(), String> {
        settings.edit(body.as_object().unwrap())
    }

    #[test]
    fn whats_missing_or_edited_by_hand() {
        let usual = json!({
            "cost": false, "kg_price": null, "edge_g": 30.0, "hide_usage": false, "check_updates": true,
            "move_projects": false,
        });
        assert_eq!(from(json!({})).view(), usual);
        let odd = json!({"cost": 1, "kg_price": "x", "edge_g": 1e9, "hide_usage": "yes", "check_updates": 0});
        assert_eq!(from(odd).view(), usual);
        assert_eq!(from(json!({"edge_g": -5, "kg_price": "19.5"})).view()["edge_g"], 0.0);
        assert_eq!(from(json!({"kg_price": "19.5"})).view()["kg_price"], 19.5);
    }

    #[test]
    fn a_change_takes_all_or_nothing() {
        let mut settings = from(json!({"cost": true, "later": 1}));
        edit(&mut settings, json!({"kg_price": "19.99", "edge_g": "45"})).unwrap();
        assert_eq!((settings.cost, settings.kg_price, settings.edge_g), (true, Some(19.99), 45.0));
        for wrong in
            [json!({"kg_price": "cheap"}), json!({"kg_price": -1}), json!({"edge_g": ""}), json!({"edge_g": null})]
        {
            let mut body = wrong;
            body["cost"] = false.into();
            assert!(edit(&mut settings, body).is_err());
            assert!(settings.cost);
        }
        edit(&mut settings, json!({"kg_price": "", "check_updates": false})).unwrap();
        let saved = json!({
            "cost": true, "later": 1, "kg_price": null, "edge_g": 45.0, "hide_usage": false, "check_updates": false,
            "move_projects": false,
        });
        assert_eq!(Value::Object(settings.write_all()), saved);
    }
}

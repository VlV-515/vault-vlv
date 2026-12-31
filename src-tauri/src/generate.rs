//! New passwords, from the random numbers of the system.

use crate::error::{AppError, Result};
use crate::model::Secret;
use bip39::Language as Words;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SIGNS: &str = "!@#$%^&*-_=+?.,:;";
/// Easy to take for another one.
const ALIKE: &str = "0O1Il";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Recipe {
    Letters { length: usize, upper: bool, digits: bool, signs: bool, clear: bool },
    Words { count: usize, spanish: bool, separator: String, capitals: bool, digit: bool },
}

#[derive(Serialize)]
pub struct Made {
    pub value: Secret,
    /// Bits of chance.
    pub bits: u32,
}

/// From 0 to `limit`, all with the same chance.
fn below(limit: usize) -> Result<usize> {
    let limit = u32::try_from(limit).ok().filter(|limit| *limit > 0).ok_or_else(|| AppError::new("recipe", ""))?;
    // The last numbers would favor the first options.
    let fair = u32::MAX - u32::MAX % limit;
    loop {
        let mut bytes = [0; 4];
        getrandom::fill(&mut bytes).map_err(|error| AppError::new("unknown", error.to_string()))?;
        let number = u32::from_le_bytes(bytes);
        if number < fair {
            return Ok((number % limit) as usize);
        }
    }
}

pub fn generate(recipe: &Recipe) -> Result<Made> {
    match recipe {
        Recipe::Letters { length, upper, digits, signs, clear } => {
            if !(8..=128).contains(length) {
                return Err(AppError::new("recipe", ""));
            }
            let sets: Vec<Vec<char>> = [(true, LOWER), (*upper, UPPER), (*digits, DIGITS), (*signs, SIGNS)]
                .into_iter()
                .filter(|(on, _)| *on)
                .map(|(_, set)| set.chars().filter(|c| !clear || !ALIKE.contains(*c)).collect())
                .collect();
            let all: Vec<char> = sets.iter().flatten().copied().collect();
            // Taken whole again until every kind is there: choosing one of each first would be less random.
            loop {
                let mut value = Zeroizing::new(String::with_capacity(*length));
                for _ in 0..*length {
                    value.push(all[below(all.len())?]);
                }
                if sets.iter().all(|set| value.chars().any(|c| set.contains(&c))) {
                    return Ok(Made { value, bits: (*length as f64 * (all.len() as f64).log2()) as u32 });
                }
            }
        }
        Recipe::Words { count, spanish, separator, capitals, digit } => {
            if !(3..=12).contains(count) || separator.chars().count() > 3 {
                return Err(AppError::new("recipe", ""));
            }
            let words = (if *spanish { Words::Spanish } else { Words::English }).word_list();
            let at = if *digit { Some(below(*count)?) } else { None };
            let mut value = Zeroizing::new(String::with_capacity(count * 12));
            for i in 0..*count {
                if i > 0 {
                    value.push_str(separator);
                }
                // Without accents, any keyboard can write them.
                let word = Zeroizing::new(crate::vault::plain(words[below(words.len())?]));
                let mut letters = word.chars();
                if let (true, Some(first)) = (*capitals, letters.next()) {
                    value.push(first.to_ascii_uppercase());
                    value.push_str(letters.as_str());
                } else {
                    value.push_str(&word);
                }
                if at == Some(i) {
                    value.push(char::from(b'0' + below(10)? as u8));
                }
            }
            let digit = if *digit { (10.0 * *count as f64).log2() } else { 0.0 };
            Ok(Made { value, bits: (*count as f64 * (words.len() as f64).log2() + digit) as u32 })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_follow_the_recipe() {
        for _ in 0..200 {
            let made = generate(&Recipe::Letters { length: 8, upper: true, digits: true, signs: true, clear: true }).unwrap();
            assert_eq!(made.value.chars().count(), 8);
            for set in [LOWER, UPPER, DIGITS, SIGNS] {
                assert!(made.value.chars().any(|c| set.contains(c)));
            }
            assert!(!made.value.chars().any(|c| ALIKE.contains(c)));
        }
        let only = generate(&Recipe::Letters { length: 40, upper: false, digits: false, signs: false, clear: false }).unwrap();
        assert!(only.value.chars().all(|c| LOWER.contains(c)) && only.bits == 188);
        assert!(generate(&Recipe::Letters { length: 7, upper: true, digits: true, signs: true, clear: false }).is_err());
    }

    #[test]
    fn words_are_plain_and_there_are_enough() {
        for spanish in [false, true] {
            let recipe = Recipe::Words { count: 5, spanish, separator: "-".into(), capitals: true, digit: true };
            let made = generate(&recipe).unwrap();
            assert_eq!(made.value.split('-').count(), 5);
            assert!(made.value.is_ascii() && made.value.chars().filter(char::is_ascii_digit).count() == 1);
            assert!(made.value.split('-').all(|word| word.starts_with(|c: char| c.is_ascii_uppercase())));
            assert!(made.bits >= 55 && generate(&recipe).unwrap().value != made.value);
        }
    }

    #[test]
    fn every_option_has_the_same_chance() {
        let mut seen = [0; 6];
        for _ in 0..12_000 {
            seen[below(6).unwrap()] += 1;
        }
        assert!(seen.iter().all(|times| (1_700..2_300).contains(times)), "{seen:?}");
    }
}

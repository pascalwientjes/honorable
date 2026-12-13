use serde::{Deserialize, Serialize};

pub const SWUAPI_BASES_URL: &str = "https://api.swuapi.com/cards?type=Base&limit=500";

/// The printing every base has once; foil, hyperspace and promo printings repeat the same card.
const STANDARD_VARIANT: &str = "Standard";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Aspect {
    Vigilance,
    Command,
    Aggression,
    Cunning,
    Neutral,
}

impl Aspect {
    pub const ALL: [Aspect; 5] = [
        Aspect::Vigilance,
        Aspect::Command,
        Aspect::Aggression,
        Aspect::Cunning,
        Aspect::Neutral,
    ];

    fn from_api(name: &str) -> Option<Aspect> {
        match name {
            "Vigilance" => Some(Aspect::Vigilance),
            "Command" => Some(Aspect::Command),
            "Aggression" => Some(Aspect::Aggression),
            "Cunning" => Some(Aspect::Cunning),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BaseSource {
    Swuapi,
    /// Added on this device from an image URL or an uploaded file.
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Base {
    /// The collector number for official bases (`SOR_025`), a generated id for custom ones.
    pub id: String,
    pub set_code: String,
    pub name: String,
    /// The base's traits, which name its planet or location (`Lothal`).
    pub location: Option<String>,
    pub aspect: Aspect,
    pub hp: u32,
    pub image_url: Option<String>,
    pub source: BaseSource,
}

#[derive(Deserialize)]
struct ApiResponse {
    cards: Vec<ApiCard>,
}

#[derive(Deserialize)]
struct ApiCard {
    collector_number: String,
    name: String,
    set_code: String,
    variant_type: String,
    hp: Option<u32>,
    #[serde(default)]
    aspects: Vec<String>,
    #[serde(default)]
    traits: Vec<String>,
    front_image_url: Option<String>,
}

impl From<ApiCard> for Base {
    fn from(card: ApiCard) -> Self {
        let aspect = card
            .aspects
            .iter()
            .find_map(|name| Aspect::from_api(name))
            .unwrap_or(Aspect::Neutral);
        let location = match card.traits.is_empty() {
            true => None,
            false => Some(card.traits.join(" / ")),
        };
        Base {
            id: card.collector_number,
            set_code: card.set_code,
            name: card.name,
            location,
            aspect,
            hp: card.hp.unwrap_or(DEFAULT_BASE_HP),
            image_url: card.front_image_url,
            source: BaseSource::Swuapi,
        }
    }
}

/// HP a base gets when the API leaves it out, and the default for a custom base.
pub const DEFAULT_BASE_HP: u32 = 30;

pub fn parse_swuapi_bases(json: &str) -> Result<Vec<Base>, serde_json::Error> {
    let response: ApiResponse = serde_json::from_str(json)?;
    Ok(response
        .cards
        .into_iter()
        .filter(|card| card.variant_type == STANDARD_VARIANT)
        .map(Base::from)
        .collect())
}

/// Ids saved by the old JavaScript app look like `SOR-025-tarkintown`; the API id is `SOR_025`.
pub fn legacy_base_id_to_collector_number(legacy_id: &str) -> Option<String> {
    let mut parts = legacy_id.split('-');
    let set_code = parts.next().filter(|part| !part.is_empty())?;
    // Custom bases were saved as `CUSTOM-<timestamp>`; a card number has at most four digits.
    let number = parts
        .next()
        .filter(|part| (1..=4).contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit()))?;
    Some(format!("{}_{number:0>3}", set_code.to_ascii_uppercase()))
}

pub fn set_codes(bases: &[Base]) -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for base in bases {
        if !codes.contains(&base.set_code) {
            codes.push(base.set_code.clone());
        }
    }
    codes
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../tests/fixtures/swuapi-bases.json");

    #[test]
    fn keeps_only_the_standard_printing() {
        let bases = parse_swuapi_bases(FIXTURE).unwrap();
        let ids: Vec<&str> = bases.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, vec!["SOR_025", "JTL_031"]);
    }

    #[test]
    fn maps_api_fields_onto_a_base() {
        let bases = parse_swuapi_bases(FIXTURE).unwrap();
        let tarkintown = &bases[0];
        assert_eq!(tarkintown.name, "Tarkintown");
        assert_eq!(tarkintown.set_code, "SOR");
        assert_eq!(tarkintown.location.as_deref(), Some("Lothal"));
        assert_eq!(tarkintown.aspect, Aspect::Aggression);
        assert_eq!(tarkintown.hp, 25);
        assert!(
            tarkintown
                .image_url
                .as_deref()
                .unwrap()
                .starts_with("https://")
        );
    }

    #[test]
    fn base_without_aspect_is_neutral() {
        let bases = parse_swuapi_bases(FIXTURE).unwrap();
        assert_eq!(bases[1].aspect, Aspect::Neutral);
    }

    #[test]
    fn converts_legacy_ids() {
        assert_eq!(
            legacy_base_id_to_collector_number("SOR-025-tarkintown").as_deref(),
            Some("SOR_025")
        );
        assert_eq!(
            legacy_base_id_to_collector_number("jtl-31-lake-country").as_deref(),
            Some("JTL_031")
        );
        assert_eq!(
            legacy_base_id_to_collector_number("CUSTOM-1730000000000"),
            None
        );
    }
}

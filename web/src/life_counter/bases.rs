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
    #[serde(default)]
    pub api_uuid: Option<String>,
    #[serde(default)]
    pub effects: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct ApiResponse {
    cards: Vec<ApiCard>,
}

#[derive(Deserialize)]
struct ApiCard {
    uuid: Option<String>,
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
    #[serde(flatten)]
    effects: ApiEffects,
}

#[derive(Deserialize)]
pub(super) struct ApiEffects {
    text: Option<String>,
    front_text: Option<String>,
    epic_action: Option<String>,
    #[serde(rename = "epicAction")]
    camel_case_epic_action: Option<String>,
    rules: Option<String>,
}

impl ApiEffects {
    fn fields(&self) -> impl Iterator<Item = &str> {
        [
            self.text.as_deref(),
            self.front_text.as_deref(),
            self.epic_action.as_deref(),
            self.camel_case_epic_action.as_deref(),
            self.rules.as_deref(),
        ]
        .into_iter()
        .flatten()
    }

    fn is_present(&self) -> bool {
        self.fields().next().is_some()
    }

    pub(super) fn into_lines(self) -> Vec<String> {
        let mut lines = Vec::new();
        for value in self.fields() {
            let value = value.trim();
            if !value.is_empty() && !lines.iter().any(|line| line == value) {
                lines.push(value.to_owned());
            }
        }
        lines
    }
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
            api_uuid: card.uuid,
            effects: card.effects.is_present().then(|| card.effects.into_lines()),
        }
    }
}

/// HP a base gets when the API leaves it out, and the default for a custom base.
pub const DEFAULT_BASE_HP: u32 = 30;

/// One base per set, name and location, as in the old app. The Standard printing wins; a base that only exists as a
/// promo or foil printing (the P25, P26 and GG sets) keeps the first printing the API lists.
pub fn parse_swuapi_bases(json: &str) -> Result<Vec<Base>, serde_json::Error> {
    let response: ApiResponse = serde_json::from_str(json)?;
    let mut bases: Vec<(Base, bool)> = Vec::new();
    for card in response.cards {
        let is_standard = card.variant_type == STANDARD_VARIANT;
        let base = Base::from(card);
        let same_base = bases.iter_mut().find(|(kept, _)| {
            kept.set_code == base.set_code
                && kept.name == base.name
                && kept.location == base.location
        });
        match same_base {
            Some(kept) if is_standard && !kept.1 => *kept = (base, true),
            Some(_) => {}
            None => bases.push((base, is_standard)),
        }
    }
    Ok(bases.into_iter().map(|(base, _)| base).collect())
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
    fn keeps_one_printing_per_base_preferring_standard() {
        let bases = parse_swuapi_bases(FIXTURE).unwrap();
        let ids: Vec<&str> = bases.iter().map(|b| b.id.as_str()).collect();
        // SOR_291 is the Hyperspace printing of Tarkintown; P25_098 (Theed Palace) only exists as a promo.
        assert_eq!(ids, vec!["SOR_025", "JTL_031", "P25_098"]);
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
        assert_eq!(
            tarkintown.api_uuid.as_deref(),
            Some("019d3177-24af-778a-888d-a793b5cb5461")
        );
        assert_eq!(tarkintown.effects, None);
        assert!(
            tarkintown
                .image_url
                .as_deref()
                .unwrap()
                .starts_with("https://")
        );
    }

    #[test]
    fn reads_ability_and_epic_action_from_card_details() {
        let effects: ApiEffects = serde_json::from_str(
            r#"{"text":"An ongoing effect.", "epicAction":"Epic Action: Deal 2 damage.", "rules":"An ongoing effect."}"#,
        )
        .unwrap();
        assert_eq!(
            effects.into_lines(),
            ["An ongoing effect.", "Epic Action: Deal 2 damage."]
        );
    }

    #[test]
    fn accepts_live_cards_with_both_spellings_of_api_fields() {
        let bases = parse_swuapi_bases(
            r#"{"cards":[{
                "collector_number":"SOR_025", "name":"Tarkintown", "set_code":"SOR",
                "variant_type":"Standard", "variantType":"Standard",
                "text":"A base ability.", "front_text":"A base ability.",
                "epic_action":null, "epicAction":null
            }]}"#,
        )
        .unwrap();
        assert_eq!(bases[0].effects, Some(vec!["A base ability.".to_owned()]));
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

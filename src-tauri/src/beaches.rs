//! Curated beaches of the Pernambuco coast, north to south.
//!
//! Coordinates are approximate (within about a kilometre). The sea-level model snaps to a grid of roughly
//! 9 km, so this does not matter for tides; it matters a little for local wind and rain.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Beach {
    pub id: &'static str,
    pub name: &'static str,
    pub municipality: &'static str,
    pub latitude: f64,
    pub longitude: f64,
}

const fn beach(id: &'static str, name: &'static str, municipality: &'static str, latitude: f64, longitude: f64) -> Beach {
    Beach { id, name, municipality, latitude, longitude }
}

pub const BEACHES: &[Beach] = &[
    beach("pilar", "Praia do Pilar", "Ilha de Itamaracá", -7.7500, -34.8350),
    beach("carmo", "Praia do Carmo", "Olinda", -8.0080, -34.8450),
    beach("pina", "Praia do Pina", "Recife", -8.0900, -34.8780),
    beach("boa-viagem", "Praia de Boa Viagem", "Recife", -8.1250, -34.8920),
    beach("piedade", "Praia de Piedade", "Jaboatão dos Guararapes", -8.1740, -34.9150),
    beach("paiva", "Praia de Paiva", "Cabo de Santo Agostinho", -8.2430, -34.9190),
    beach("gaibu", "Praia de Gaibu", "Cabo de Santo Agostinho", -8.3680, -34.9430),
    beach("muro-alto", "Praia de Muro Alto", "Ipojuca", -8.4370, -34.9830),
    beach("porto-de-galinhas", "Porto de Galinhas", "Ipojuca", -8.5050, -35.0060),
    beach("maracaipe", "Praia de Maracaípe", "Ipojuca", -8.5310, -35.0090),
    beach("carneiros", "Praia dos Carneiros", "Tamandaré", -8.7070, -35.0880),
    beach("tamandare", "Praia de Tamandaré", "Tamandaré", -8.7560, -35.1000),
    beach("noronha", "Fernando de Noronha", "Fernando de Noronha", -3.8540, -32.4260),
];

pub fn find(id: &str) -> Option<&'static Beach> {
    BEACHES.iter().find(|b| b.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_coordinates_are_on_the_pernambuco_coast() {
        for (i, b) in BEACHES.iter().enumerate() {
            assert!(BEACHES[i + 1..].iter().all(|o| o.id != b.id), "duplicate id {}", b.id);
            // Pernambuco spans roughly 7.2 S to 9.5 S on the mainland, plus Fernando de Noronha at about 3.9 S.
            assert!((-9.5..=-3.5).contains(&b.latitude), "{} latitude {}", b.id, b.latitude);
            assert!((-35.5..=-32.0).contains(&b.longitude), "{} longitude {}", b.id, b.longitude);
        }
        assert!(find("boa-viagem").is_some() && find("nowhere").is_none());
    }
}

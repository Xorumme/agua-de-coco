// Adapted from VODKA v0.8.0 / larp-more-better v0.7.0, GPL-3.0-or-later (862f596).
//! The achievements' names and what each asks for.
//!
//! Titles are the published English ones, in the published order. That order
//! is the title's own numbering: its achievement table holds the same targets
//! (250 stunts for 14, 42 ranges for 16, 250,000 for 51 and 17 others).
//! The Portuguese titles and all descriptions are ours. The launcher's language
//! picks one ([`super::english`]). A player may replace any of them in
//! `<data>/<title_id>/achievements-catalog.tsv`, beside `achievements.json`.

use std::collections::BTreeMap;
use std::path::Path;

use super::AchievementTier;

/// Known Xbox Series TitleIds that use the built-in list.
pub const PRIMARY_TITLE_IDS: &[u32] = &[0x7952_987A, 0x2053_159A];
/// Ours: the last one, once `1..=54` are at 100%.
pub const PLATINUM_ID: u32 = 1000;
/// Base achievement count required to unlock `PLATINUM_ID`.
pub const BASE_COUNT: u32 = 54;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogEntry {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub gamerscore: u16,
    pub tier: AchievementTier,
    pub max_value: u32,
    pub hidden: bool,
}

#[derive(Clone, Copy)]
struct StaticEntry {
    id: u32,
    /// English, then Portuguese.
    title: [&'static str; 2],
    description: [&'static str; 2],
    gamerscore: u16,
    tier: AchievementTier,
    max_value: u32,
    hidden: bool,
}

const fn entry(
    id: u32,
    title: [&'static str; 2],
    description: [&'static str; 2],
    gamerscore: u16,
    tier: AchievementTier,
    max_value: u32,
    hidden: bool,
) -> StaticEntry {
    StaticEntry {
        id,
        title,
        description,
        gamerscore,
        tier,
        max_value,
        hidden,
    }
}

/// `1..=54` add up to 1000G. Secret ones are masked until unlocked.
#[rustfmt::skip]
const BUILTIN_CATALOG: [StaticEntry; 55] = [
    entry(1, ["Just Like Paradise", "Igualzinho ao Paraiso"], ["Finish the mission Gone Fishing.", "Conclua a missao Gone Fishing."], 5, AchievementTier::Bronze, 1, true),
    entry(2, ["Paradise Lost", "Paraiso Perdido"], ["Finish chapter 1.", "Conclua o capitulo 1."], 20, AchievementTier::Bronze, 1, true),
    entry(3, ["T**s Ass Drug Money", "P**tos, Bunda, Droga e Grana"], ["Finish chapter 2.", "Conclua o capitulo 2."], 20, AchievementTier::Bronze, 1, true),
    entry(4, ["Vice City, Baby!", "Vice City, Baby!"], ["Finish chapter 3.", "Conclua o capitulo 3."], 20, AchievementTier::Bronze, 1, true),
    entry(5, ["Top Of The World, Ma", "No Topo do Mundo, Mae"], ["Finish chapter 4.", "Conclua o capitulo 4."], 20, AchievementTier::Bronze, 1, true),
    entry(6, ["You Gotta Know When to Get Off", "Tem Que Saber a Hora de Descer"], ["Finish the last mission.", "Conclua a missao final."], 50, AchievementTier::Gold, 1, true),
    entry(7, ["Trust", "Confianca"], ["Finish the mission Breakfast Run.", "Conclua a missao Breakfast Run."], 10, AchievementTier::Bronze, 1, true),
    entry(8, ["Break the Bank", "Quebrando a Banca"], ["Finish the mission The Cartel Heist.", "Conclua a missao The Cartel Heist."], 25, AchievementTier::Bronze, 1, true),
    entry(9, ["Family Matters", "Assunto de Familia"], ["Finish the mission Child's Play.", "Conclua a missao Child's Play."], 15, AchievementTier::Bronze, 1, true),
    entry(10, ["DWNFALL", "DWNFALL"], ["Finish the mission Headliners.", "Conclua a missao Headliners."], 15, AchievementTier::Bronze, 1, true),
    entry(11, ["Hi-Jacked", "Sequestro nas Alturas"], ["Finish the mission VCIA Takedown.", "Conclua a missao VCIA Takedown."], 25, AchievementTier::Bronze, 1, true),
    entry(12, ["Snow Storm", "Nevasca"], ["Finish the mission Operation Savage Glory.", "Conclua a missao Operation Savage Glory."], 25, AchievementTier::Bronze, 1, true),
    entry(13, ["A Long Road", "Uma Longa Estrada"], ["Reach 100% of the game.", "Chegue a 100% do jogo."], 100, AchievementTier::Gold, 100, false),
    entry(14, ["Cunning Stunts", "Manobras Ardilosas"], ["Land 250 stunts.", "Conclua 250 manobras."], 40, AchievementTier::Silver, 250, false),
    entry(15, ["Master of None", "Mestre de Nada"], ["Try each kind of activity once.", "Experimente cada tipo de atividade uma vez."], 20, AchievementTier::Bronze, 9, false),
    entry(16, ["The Shootist", "O Atirador"], ["Win gold in every shooting range challenge.", "Ganhe ouro em todos os desafios de tiro ao alvo."], 40, AchievementTier::Silver, 42, false),
    entry(17, ["Top Fun", "Top Fun"], ["Win a Top Fun drone race at each location.", "Venca uma corrida de drones Top Fun em cada local."], 15, AchievementTier::Bronze, 14, false),
    entry(18, ["Earn Cash, Not Kudos", "Ganhe Grana, Nao Elogios"], ["Win 20 different races.", "Venca 20 corridas diferentes."], 20, AchievementTier::Bronze, 20, false),
    entry(19, ["Baited My Tackle", "Mordeu a Minha Isca"], ["Beat Cal in a fishing challenge.", "Venca o Cal em um desafio de pesca."], 10, AchievementTier::Bronze, 1, false),
    entry(20, ["Stick Fiddler", "Mestre do Fliperama"], ["Finish an arcade game.", "Termine um jogo de fliperama."], 10, AchievementTier::Bronze, 1, false),
    entry(21, ["Road to Rehabilitation", "Rumo a Reabilitacao"], ["Finish Andy's last mission.", "Conclua a ultima missao do Andy."], 15, AchievementTier::Bronze, 1, true),
    entry(22, ["This Was No Boat Accident", "Isso Nao Foi Acidente de Barco"], ["Finish Kenton's last mission.", "Conclua a ultima missao do Kenton."], 15, AchievementTier::Bronze, 1, true),
    entry(23, ["The Lone Rider", "O Cavaleiro Solitario"], ["Finish Billy's last mission.", "Conclua a ultima missao do Billy."], 15, AchievementTier::Bronze, 1, true),
    entry(24, ["Strangers & Freaks", "Estranhos e Malucos"], ["Finish 8 strangers' stories across Leonida.", "Conclua 8 historias de desconhecidos por Leonida."], 30, AchievementTier::Silver, 8, false),
    entry(25, ["Supply & Demand", "Oferta e Procura"], ["Finish Randy's last mission.", "Conclua a ultima missao do Randy."], 20, AchievementTier::Bronze, 1, true),
    entry(26, ["Spin On This!", "Gira Essa!"], ["Finish Tyrone's last mission.", "Conclua a ultima missao do Tyrone."], 15, AchievementTier::Bronze, 1, true),
    entry(27, ["Positive Mental Attitude", "Pensamento Positivo"], ["Meditate at every spot in Leonida.", "Medite em todos os pontos de Leonida."], 10, AchievementTier::Bronze, 18, false),
    entry(28, ["Fair Game", "Caca Liberada"], ["Hunt a unique animal for Bret.", "Cace um animal unico para o Bret."], 15, AchievementTier::Bronze, 1, true),
    entry(29, ["Don't Touch My Deck", "Nao Mexa no Meu Baralho"], ["Complete 3 card collections.", "Complete 3 colecoes de cartas."], 30, AchievementTier::Silver, 3, false),
    entry(30, ["You WAiNKer!", "Seu WAiNKer!"], ["Use WAiNK at 100 places.", "Use o WAiNK em 100 locais."], 30, AchievementTier::Silver, 100, false),
    entry(31, ["One Last Thing", "So Mais Uma Coisa"], ["Finish 50 challenges.", "Conclua 50 desafios."], 5, AchievementTier::Bronze, 50, false),
    entry(32, ["Hot Together", "Quentes Juntos"], ["Escape a 4 star wanted level with your partner.", "Escape com o parceiro de 4 estrelas de procurado."], 20, AchievementTier::Bronze, 1, false),
    entry(33, ["Retail Therapy", "Terapia de Compras"], ["Rob 3 stores in a row with your partner without losing the wanted level.", "Roube 3 lojas seguidas com o parceiro sem perder o nivel de procurado."], 20, AchievementTier::Bronze, 1, false),
    entry(34, ["Whip It Good", "Colecao de Maquinas"], ["Discover 100 vehicles.", "Descubra 100 veiculos."], 20, AchievementTier::Bronze, 100, false),
    entry(35, ["Gunslinger", "Pistoleiro"], ["Take down 5 enemies in a single use of Combat Focus.", "Derrube 5 inimigos em um unico uso do Foco de Combate."], 10, AchievementTier::Bronze, 1, false),
    entry(36, ["Catch Me If You Can", "Prenda-me Se For Capaz"], ["Play an off-hours match at VCIA.", "Faca uma partida fora do horario no VCIA."], 10, AchievementTier::Bronze, 1, true),
    entry(37, ["Challenging Tank", "Tanque Desafiador"], ["A secret achievement with a Rhino.", "Uma conquista secreta com um Rhino."], 10, AchievementTier::Bronze, 1, true),
    entry(38, ["Sneakthief", "Ladrao Sorrateiro"], ["Rob a jewelry store without being seen.", "Roube uma joalheria sem ser visto."], 10, AchievementTier::Bronze, 1, false),
    entry(39, ["Maximum Withdrawal", "Saque Maximo"], ["Rob 5 bank vaults and escape.", "Roube 5 cofres de banco e escape."], 40, AchievementTier::Silver, 5, false),
    entry(40, ["A Classic Blitz Play", "Uma Blitz Classica"], ["Rob an armored truck and escape.", "Roube um carro-forte e escape."], 10, AchievementTier::Bronze, 1, false),
    entry(41, ["The Goodtime State", "O Estado da Diversao"], ["Explore all of Leonida.", "Explore toda Leonida."], 20, AchievementTier::Bronze, 52, false),
    entry(42, ["Pest Control", "Controle de Pragas"], ["Rob an illegal operation of each gang.", "Roube uma operacao ilegal de cada gangue."], 20, AchievementTier::Bronze, 9, false),
    entry(43, ["In The Beginning...", "No Principio..."], ["Have a drink with a view in Ocean Beach.", "Tome um drinque com vista em Ocean Beach."], 5, AchievementTier::Bronze, 1, true),
    entry(44, ["Capital Offense", "Crime Capital"], ["Leave a car dealership by smashing your way out.", "Saia de uma concessionaria quebrando tudo."], 5, AchievementTier::Bronze, 1, true),
    entry(45, ["Let's Go Bowling", "Vamos Jogar Boliche"], ["Go bowling at Kolt & Associates.", "Jogue no boliche da Kolt & Associates."], 5, AchievementTier::Bronze, 1, true),
    entry(46, ["Personal Best", "Recorde Pessoal"], ["A partnership that turns heads.", "Uma parceria que chama atencao."], 5, AchievementTier::Bronze, 1, true),
    entry(47, ["Actions Speak Louder", "Atitudes Falam Mais Alto"], ["Choices made, for better or worse.", "Escolhas feitas, para o bem ou para o mal."], 5, AchievementTier::Bronze, 500, true),
    entry(48, ["Bad Luck, I Guess", "Azar, Eu Acho"], ["Second time lucky.", "Na segunda vez da certo."], 5, AchievementTier::Bronze, 1, true),
    entry(49, ["The Truth Is Out There", "A Verdade Esta La Fora"], ["What just happened?", "O que foi que acabou de acontecer?"], 5, AchievementTier::Bronze, 1, true),
    entry(50, ["Ten Pin", "Strike!"], ["Knock someone down with a strike from inside the car.", "Derrube alguem com um golpe de dentro do carro."], 5, AchievementTier::Bronze, 1, true),
    entry(51, ["Dime on the Dollar", "Dez Centavos por Dolar"], ["Launder $250,000 in marked bills with your contacts.", "Lave $250.000 em notas marcadas com seus contatos."], 20, AchievementTier::Bronze, 250_000, false),
    entry(52, ["Treat Yo Self", "Voce Merece"], ["Spend $100,000 in stores.", "Gaste $100.000 nas lojas."], 15, AchievementTier::Bronze, 100_000, false),
    entry(53, ["Little Boxes", "Caixinhas"], ["Buy every garage.", "Compre todas as garagens."], 15, AchievementTier::Bronze, 8, false),
    entry(54, ["On the Spot", "Na Hora"], ["Register 10 vehicles in the Scooter Bros. app.", "Registre 10 veiculos no app Scooter Bros."], 15, AchievementTier::Bronze, 10, false),
    // Awarded here once the other 54 are done.
    entry(PLATINUM_ID, ["Vice Got a Price!", "Todo Vicio Tem Seu Preco!"], ["Unlock every other achievement.", "Desbloqueie todas as outras conquistas."], 0, AchievementTier::Platinum, BASE_COUNT, false),
];

/// Returns whether `title_id` uses the built-in 55-entry catalog.
pub fn is_primary_title(title_id: u32) -> bool {
    PRIMARY_TITLE_IDS.contains(&title_id)
}

/// Active metadata catalog for a title, optionally merged with a user TSV override.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub has_platinum: bool,
    entries: BTreeMap<u32, CatalogEntry>,
}

impl Catalog {
    /// Builds the default catalog for `title_id`, applying an optional TSV override file.
    pub fn for_title(title_id: u32, override_tsv: Option<&Path>) -> Self {
        let mut catalog = if is_primary_title(title_id) {
            Self::builtin_primary()
        } else {
            Self {
                has_platinum: false,
                entries: BTreeMap::new(),
            }
        };
        if let Some(path) = override_tsv
            && let Ok(text) = std::fs::read_to_string(path)
        {
            catalog.apply_tsv(&text);
        }
        catalog
    }

    pub fn builtin_primary() -> Self {
        Self::builtin_in(super::english())
    }

    fn builtin_in(english: bool) -> Self {
        let language = usize::from(!english);
        let mut entries = BTreeMap::new();
        for item in BUILTIN_CATALOG {
            entries.insert(
                item.id,
                CatalogEntry {
                    id: item.id,
                    title: item.title[language].to_owned(),
                    description: item.description[language].to_owned(),
                    gamerscore: item.gamerscore,
                    tier: item.tier,
                    max_value: item.max_value,
                    hidden: item.hidden,
                },
            );
        }
        Self {
            has_platinum: true,
            entries,
        }
    }

    /// Parses a tab-separated override file:
    /// `id\ttitle\tdescription[\tgamerscore[\ttier[\thidden[\tmax_value]]]]`
    pub fn apply_tsv(&mut self, text: &str) {
        for raw_line in text.lines() {
            let line = raw_line.trim_start_matches('\u{feff}').trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 2 {
                continue;
            }
            let Ok(id) = cols[0].trim().parse::<u32>() else {
                continue; // Skips header rows such as `id\ttitle\tdescription`.
            };
            if id == 0 || id > 4096 {
                continue;
            }
            let title = cols[1].trim();
            if title.is_empty() || title.len() > 256 {
                continue;
            }
            let desc = cols.get(2).map(|s| s.trim()).unwrap_or("");
            let existing = self.entries.get(&id).cloned();
            let gamerscore = cols
                .get(3)
                .and_then(|s| s.trim().parse::<u16>().ok())
                .or_else(|| existing.as_ref().map(|e| e.gamerscore))
                .unwrap_or(0);
            let tier = cols
                .get(4)
                .and_then(|s| parse_tier(s))
                .or_else(|| existing.as_ref().map(|e| e.tier))
                .unwrap_or(AchievementTier::Bronze);
            let hidden = cols
                .get(5)
                .and_then(|s| parse_bool(s))
                .or_else(|| existing.as_ref().map(|e| e.hidden))
                .unwrap_or(false);
            let max_value = cols
                .get(6)
                .and_then(|s| s.trim().parse::<u32>().ok())
                .filter(|&v| v > 0)
                .or_else(|| existing.as_ref().map(|e| e.max_value))
                .unwrap_or(1);
            let description = if desc.is_empty() {
                existing
                    .map(|e| e.description)
                    .unwrap_or_else(|| by_progress().to_owned())
            } else {
                desc.to_owned()
            };
            self.entries.insert(
                id,
                CatalogEntry {
                    id,
                    title: title.to_owned(),
                    description,
                    gamerscore,
                    tier,
                    max_value,
                    hidden,
                },
            );
            if id == PLATINUM_ID {
                self.has_platinum = true;
            }
        }
    }

    pub fn get(&self, id: u32) -> Option<&CatalogEntry> {
        self.entries.get(&id)
    }

    /// Resolves metadata for `id`, synthesizing a clean generic fallback for unknown titles/IDs.
    pub fn resolve(&self, id: u32) -> CatalogEntry {
        if let Some(found) = self.entries.get(&id) {
            return found.clone();
        }
        CatalogEntry {
            id,
            title: super::say(&format!("Achievement {id}"), &format!("Conquista {id}")).to_owned(),
            description: by_progress().to_owned(),
            gamerscore: 0,
            tier: AchievementTier::Bronze,
            max_value: 1,
            hidden: false,
        }
    }

    pub fn base_total_count(&self) -> u16 {
        if self.has_platinum {
            BASE_COUNT as u16
        } else {
            self.entries.keys().filter(|&&id| id != PLATINUM_ID).count() as u16
        }
    }

    #[cfg(test)]
    pub fn total_gamerscore(&self) -> u32 {
        self.entries
            .values()
            .filter(|e| e.id != PLATINUM_ID)
            .map(|e| u32::from(e.gamerscore))
            .sum()
    }
}

fn by_progress() -> &'static str {
    super::say("Unlocked by progress in the game.", "Desbloqueada pelo progresso no jogo.")
}

fn parse_tier(raw: &str) -> Option<AchievementTier> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "bronze" | "standard" | "common" => Some(AchievementTier::Bronze),
        "silver" => Some(AchievementTier::Silver),
        "gold" | "rare" => Some(AchievementTier::Gold),
        "mythic" | "platinum" => Some(AchievementTier::Platinum),
        _ => None,
    }
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" | "hidden" | "secret" => Some(true),
        "0" | "false" | "no" | "off" | "visible" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_catalog_has_55_entries_1000g_and_verified_max_values() {
        let cat = Catalog::builtin_primary();
        assert_eq!(cat.entries.len(), 55);
        assert!(cat.has_platinum);
        for id in 1..=BASE_COUNT {
            assert!(cat.get(id).is_some(), "missing base id {id}");
        }
        let plat = cat.get(PLATINUM_ID).expect("missing platinum id 1000");
        assert_eq!(plat.gamerscore, 0);
        assert_eq!(plat.tier, AchievementTier::Platinum);
        assert_eq!(plat.max_value, BASE_COUNT);
        assert_eq!(cat.total_gamerscore(), 1000);

        let verified_targets: &[(u32, u32)] = &[
            (13, 100),
            (14, 250),
            (15, 9),
            (16, 42),
            (17, 14),
            (18, 20),
            (24, 8),
            (27, 18),
            (29, 3),
            (30, 100),
            (31, 50),
            (34, 100),
            (39, 5),
            (41, 52),
            (42, 9),
            (47, 500),
            (51, 250_000),
            (52, 100_000),
            (53, 8),
            (54, 10),
        ];
        for &(id, expected_max) in verified_targets {
            assert_eq!(cat.get(id).unwrap().max_value, expected_max, "id {id}");
        }
    }

    #[test]
    fn tiers_add_up_to_the_published_list() {
        let sum = |tier| {
            let of = BUILTIN_CATALOG.iter().filter(|e| e.tier == tier);
            (of.clone().count(), of.map(|e| u32::from(e.gamerscore)).sum::<u32>())
        };
        assert_eq!(sum(AchievementTier::Bronze), (46, 640));
        assert_eq!(sum(AchievementTier::Silver), (6, 210));
        assert_eq!(sum(AchievementTier::Gold), (2, 150));
        assert_eq!(sum(AchievementTier::Platinum), (1, 0));
        // What the overlay shows has no accents, like the rest of F10.
        assert!(BUILTIN_CATALOG.iter().all(|e| e.title.iter().chain(&e.description).all(|s| s.is_ascii() && !s.is_empty())));
    }

    #[test]
    fn the_launcher_language_picks_titles_and_descriptions() {
        let (en, pt) = (Catalog::builtin_in(true), Catalog::builtin_in(false));
        assert_eq!(en.get(2).unwrap().title, "Paradise Lost");
        assert_eq!(en.get(2).unwrap().description, "Finish chapter 1.");
        assert_eq!(pt.get(2).unwrap().title, "Paraiso Perdido");
        assert_eq!(pt.get(2).unwrap().description, "Conclua o capitulo 1.");
        assert!(en.entries.keys().eq(pt.entries.keys()));
    }

    #[test]
    fn unknown_title_falls_back_and_tsv_overrides_apply() {
        let mut cat = Catalog::for_title(0x1234_5678, None);
        assert!(!cat.has_platinum);
        let generic = cat.resolve(7);
        assert_eq!(generic.title, "Conquista 7");
        assert_eq!(generic.max_value, 1);

        cat.apply_tsv("id\ttitle\tdescription\tgamerscore\ttier\thidden\tmax_value\n7\tCustom Title\tCustom desc\t25\tgold\ttrue\t12\n");
        let overridden = cat.resolve(7);
        assert_eq!(overridden.title, "Custom Title");
        assert_eq!(overridden.description, "Custom desc");
        assert_eq!(overridden.gamerscore, 25);
        assert_eq!(overridden.tier, AchievementTier::Gold);
        assert!(overridden.hidden);
        assert_eq!(overridden.max_value, 12);
    }
}

//! The rows in F10. The game definitions own the values and how they apply.
use std::borrow::Cow;

use larp_game::settings::{Choice, Page, Setting};
use crate::settings::definitions;

use crate::modules::gameinput::mnk;
use crate::modules::gameinput::remap::Set;

use super::controls::Id;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    Graphics,
    Display,
    Controls,
    KeyBindings,
    Controller,
    DualSense,
    Advanced,
}

impl Tab {
    pub(super) const ALL: [Tab; 7] = [
        Self::Graphics, Self::Display, Self::Controls, Self::KeyBindings, Self::Controller, Self::DualSense,
        Self::Advanced,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Graphics => "Imagem",
            Self::Display => "Tela",
            Self::Controls => "Controles",
            Self::KeyBindings => "Teclas",
            Self::Controller => "Controle",
            Self::DualSense => "DualSense",
            Self::Advanced => "Avancado",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Option(&'static str),
    Control(Id),
    /// One of [`PAD_ACTIONS`], or [`RESET_BUTTONS`].
    Pad(u8),
}

pub(super) struct Group {
    pub title: &'static str,
    pub note: Option<&'static str>,
    pub major: bool,
    pub items: &'static [Item],
}

const fn group(title: &'static str, items: &'static [Item]) -> Group {
    Group { title, items, note: None, major: false }
}

/// What the DualSense tab says at its top while no PlayStation controller is
/// connected.
pub(super) const FOR_PLAYSTATION: &str = "Para controles PlayStation.";

/// What only PlayStation controllers have. The text of what a PS4 controller
/// can use too says so; the rest needs a DualSense.
const PLAYSTATION: &[Group] = &[
    group("Controle", &[
        Item::Option("controller_connection"), Item::Option("controller_vibration_strength"),
        Item::Option("controller_haptics_boost"),
        Item::Option("controller_trigger_strength"), Item::Option("controller_trigger_aim"),
        Item::Option("controller_trigger_shoot"), Item::Option("controller_trigger_brake"),
        Item::Option("controller_trigger_gas"), Item::Option("controller_trigger_stiffness"),
    ]),
    group("Som e luz", &[
        Item::Option("controller_speaker"), Item::Option("controller_speaker_volume"),
        Item::Option("controller_mute_button"), Item::Option("controller_speaker_phone"),
        Item::Option("controller_cop_scanner"), Item::Option("controller_light_bar"),
        Item::Option("controller_light_bar_color"), Item::Option("controller_light_bar_jason"),
        Item::Option("controller_light_bar_lucia"), Item::Option("controller_wanted_stars"),
    ]),
    group("Touchpad", &[
        Item::Option("controller_touchpad"), Item::Option("controller_touchpad_sensitivity"),
        Item::Option("controller_touchpad_invert"), Item::Option("controller_swipe_up"),
        Item::Option("controller_swipe_up_hold"), Item::Option("controller_swipe_down"),
        Item::Option("controller_swipe_down_hold"), Item::Option("controller_swipe_left"),
        Item::Option("controller_swipe_left_hold"), Item::Option("controller_swipe_right"),
        Item::Option("controller_swipe_right_hold"),
    ]),
];

/// Whether a setting can do something in this run. One whose controller is not
/// connected still shows.
pub(super) fn usable(key: &str) -> bool {
    match key {
        // Not with the adaptive triggers turned off in the launcher.
        "controller_trigger_aim" | "controller_trigger_shoot" | "controller_trigger_brake" | "controller_trigger_gas"
        | "controller_trigger_stiffness" => cfg!(test) || crate::modules::gameinput::adaptive_triggers_available(),
        _ => true,
    }
}

/// One trigger's own strength, which is Trigger strength's until it is set.
pub(super) fn follows_trigger_strength(def: &Setting) -> bool {
    def.target.layer_default() == Some("match trigger strength")
}

/// "light bar color" as "Light bar color".
pub(super) fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

pub(super) fn groups(tab: Tab) -> &'static [Group] {
    match tab {
        Tab::Graphics => &[IMAGE, SMOOTHNESS, DETAIL, EFFECTS, EXPERIMENTAL],
        Tab::Display => &[SCREEN, BRIGHTNESS, CAMERA, OVERLAYS, ACHIEVEMENTS],
        Tab::Controls => CONTROLS,
        Tab::KeyBindings => BINDINGS,
        Tab::Controller => BUTTONS,
        Tab::DualSense => PLAYSTATION,
        Tab::Advanced => &[RENDERING, OVERRIDES, SHADOWS, LIGHTING, WATER, TEXTURES, WORLD],
    }
}

const OVERRIDES: Group = Group {
    title: "Ajustes internos do motor",
    note: Some("Ajustes de console que nunca foram testados no PC. Alguns nao fazem nada, e outros podem quebrar a imagem."),
    major: true,
    items: &[],
};

const CONTROLS: &[Group] = &[
    group("Mouse", &[
        Item::Control(Id::AimSensitivity),
        Item::Control(Id::StickSensitivity),
        Item::Control(Id::InvertY),
        Item::Control(Id::WheelWeaponSwitch),
    ]),
    group("Teclado", &[
        Item::Control(Id::SprintMode),
        Item::Control(Id::NativeActions),
        Item::Control(Id::AutoPadLayout),
        Item::Control(Id::PromptStyle),
    ]),
    group("Dirigindo", &[
        Item::Control(Id::KeyboardDriving),
        Item::Control(Id::VehicleAutoCenter),
        Item::Control(Id::GasRamp),
    ]),
    group("Aeronaves", &[Item::Control(Id::AircraftBumperYaw), Item::Control(Id::AircraftTenkeyless)]),
    CONTROLLER,
];

// Resolve names at compile time so rearranging mnk::CONTROLS cannot move a binding to the wrong group.
const fn bind(key: &str) -> Item {
    let mut i = 0;
    while i < mnk::CONTROLS.len() {
        let candidate = mnk::CONTROLS[i].key.as_bytes();
        if candidate.len() == key.len() {
            let mut j = 0;
            while j < key.len() && candidate[j] == key.as_bytes()[j] {
                j += 1;
            }
            if j == key.len() {
                return Item::Control(Id::Bind(i));
            }
        }
        i += 1;
    }
    panic!("unknown binding")
}

const BINDINGS: &[Group] = &[
    group("A pe", &[
        bind("MoveUp"), bind("MoveDown"), bind("MoveLeft"), bind("MoveRight"),
        bind("A"), bind("X"), bind("LS"), bind("RS"), bind("Dive"), bind("Sprint"),
    ]),
    group("Combate", &[
        bind("RT"), bind("LT"), bind("B"), bind("LB"), bind("RB"),
        bind("QuickThrow"), bind("SwitchShoulder"), bind("Focus"),
    ]),
    group("Veiculos", &[
        bind("Y"), bind("Handbrake"), bind("Horn"), bind("Headlights"), bind("VehicleAim"),
    ]),
    group("Aeronaves", &[
        bind("AircraftYawLeft"), bind("AircraftYawRight"), bind("AircraftPitchForward"),
        bind("AircraftPitchBack"), bind("AircraftGear"), bind("AircraftRollLeft"),
        bind("AircraftRollRight"), bind("AircraftFire"),
    ]),
    group("Telefone e menus", &[
        bind("DpadRight"), bind("DpadUp"), bind("View"), bind("Menu"), bind("DpadDown"), bind("DpadLeft"),
    ]),
    group("Minijogos", &[
        bind("RightStickMouse"), bind("LookUp"), bind("LookDown"), bind("LookLeft"), bind("LookRight"),
    ]),
    group("Padroes", &[Item::Control(Id::ResetDefaults)]),
];

/// What works with every controller. The sticks are in the Controls tab.
///
/// Each row is an action of the game, as the Key bindings tab lists them: the
/// row shows which buttons do it now in its set (see
/// `crate::modules::gameinput::remap::Set`) and binds another (see
/// `change::bind_button`). Swimming is on foot: the game does not say when the
/// player swims.
const BUTTONS: &[Group] = &[
    group("A pe", &[Item::Pad(0), Item::Pad(1), Item::Pad(2), Item::Pad(3), Item::Pad(4), Item::Pad(5), Item::Pad(6)]),
    group("Combate", &[Item::Pad(7), Item::Pad(8), Item::Pad(9), Item::Pad(10), Item::Pad(11)]),
    group("Dirigindo", &[
        Item::Pad(12), Item::Pad(13), Item::Pad(14), Item::Pad(15), Item::Pad(16), Item::Pad(17), Item::Pad(18),
        Item::Pad(19), Item::Pad(20), Item::Pad(21),
    ]),
    Group {
        title: "Voando",
        note: Some(FLYING),
        major: false,
        items: &[
            Item::Pad(22), Item::Pad(23), Item::Pad(24), Item::Pad(25), Item::Pad(26), Item::Pad(27), Item::Pad(28),
            Item::Pad(29),
        ],
    },
    Group {
        title: "Barcos e natacao",
        note: Some(SWIMMING),
        major: false,
        items: &[
            Item::Pad(30), Item::Pad(31), Item::Pad(32), Item::Pad(33), Item::Pad(34), Item::Pad(35), Item::Pad(36),
            Item::Pad(37),
        ],
    },
    group("Telefone e menus", &[Item::Pad(38), Item::Pad(39), Item::Pad(40), Item::Pad(41)]),
    group("DualSense Edge", &[
        Item::Option("controller_edge_left_paddle"), Item::Option("controller_edge_right_paddle"),
        Item::Option("controller_edge_left_fn"), Item::Option("controller_edge_right_fn"),
    ]),
    group("Padroes", &[Item::Pad(RESET_BUTTONS)]),
];

/// Under Flying.
const FLYING: &str = "Giro da aeronave no L1/R1 (em Controles) poe o giro no L1/R1, o tiro na Cruz e a roda de armas no Quadrado.";
/// Under Boats and swimming.
const SWIMMING: &str = "Nadar usa os botoes do grupo A pe. Mudar um aqui muda la tambem.";

/// The row that puts every action back on its own button, in every set.
pub(super) const RESET_BUTTONS: u8 = u8::MAX;

/// The words of row `at` of the Controller tab.
pub(super) fn pad_words(at: u8) -> Words {
    match PAD_ACTIONS.get(usize::from(at)) {
        Some(a) => a.words,
        None => Words {
            label: "Restaurar botoes do controle",
            about: "Devolve cada acao ao botao original dela, a pe e em todos os veiculos.",
        },
    }
}

/// A row of the Controller tab: an action, the set of buttons it is done with
/// (`None`: every set alike), and the button that does it by default, in the
/// order remapping has.
#[derive(Clone, Copy, Debug)]
pub(super) struct PadAction {
    pub words: Words,
    pub set: Option<Set>,
    pub button: usize,
}

impl PadAction {
    /// The same action while "Aircraft bumper yaw" is on: L1 and R1 turn the
    /// nose and Cross fires, so those are the buttons the row is about.
    pub(super) const fn with_bumper_yaw(self) -> Self {
        let button = match (self.set, self.button) {
            (Some(Set::Fly), 2) => 4,
            (Some(Set::Fly), 1) => 5,
            (Some(Set::Fly), 5) => 0,
            (_, button) => button,
        };
        Self { button, ..self }
    }
}

/// What binding an action row does, after what the action is.
macro_rules! pad {
    ($label:literal, $set:expr, $button:literal, $about:literal) => {
        PadAction {
            words: Words {
                label: $label,
                about: concat!(
                    $about,
                    " Aperte Cruz ou Enter e depois o botao novo; Esc ou 5 segundos cancela. O botao antigo fica com \
                     a acao do novo. So durante o jogo."
                ),
            },
            set: $set,
            button: $button,
        }
    };
}

/// The Controller tab's actions, by their [`Item::Pad`] number.
pub(super) const PAD_ACTIONS: &[PadAction] = &[
    pad!("Correr / Confirmar", Some(Set::Foot), 0, "Corre a pe, nada mais rapido e confirma."),
    pad!("Pular / Escalar", Some(Set::Foot), 2, "Pula e escala a pe."),
    pad!("Agachar", Some(Set::Foot), 8, "Agacha a pe."),
    pad!("Olhar para tras", Some(Set::Foot), 9, "Olha para tras a pe."),
    pad!("Entrar no veiculo", Some(Set::Foot), 3, "Entra em um veiculo."),
    pad!("Interagir", Some(Set::Foot), 13, "Interage e abre o menu do parceiro."),
    pad!("Direcional esquerdo", Some(Set::Foot), 12, "A acao de contexto da esquerda, a pe."),
    pad!("Atirar", Some(Set::Foot), 7, "Atira ou ataca."),
    pad!("Mirar", Some(Set::Foot), 6, "Mira."),
    pad!("Recarregar / Cancelar", Some(Set::Foot), 1, "Recarrega, cancela e ataca de perto."),
    pad!("Roda de armas", Some(Set::Foot), 4, "Segure para abrir a roda de armas."),
    pad!("Proteger-se", Some(Set::Foot), 5, "Busca cobertura."),
    pad!("Acelerar", Some(Set::Drive), 7, "Acelera o carro ou a moto."),
    pad!("Frear", Some(Set::Drive), 6, "Freia o carro ou a moto."),
    pad!("Freio de mao", Some(Set::Drive), 0, "O freio de mao."),
    pad!("Buzina", Some(Set::Drive), 8, "A buzina."),
    pad!("Atirar do veiculo", Some(Set::Drive), 5, "Atira do carro ou da moto."),
    pad!("Roda de armas", Some(Set::Drive), 4, "Segure para abrir a roda de armas dirigindo."),
    pad!("Olhar para tras", Some(Set::Drive), 9, "Olha para tras dirigindo."),
    pad!("Radio", Some(Set::Drive), 12, "O radio."),
    pad!("Farois", Some(Set::Drive), 13, "Os farois."),
    pad!("Sair do veiculo", Some(Set::Drive), 3, "Sai do carro ou da moto."),
    pad!("Acelerar / Potencia", Some(Set::Fly), 7, "Potencia do aviao, do helicoptero ou do dirigivel."),
    pad!("Girar para a esquerda", Some(Set::Fly), 2, "Vira o nariz para a esquerda."),
    pad!("Girar para a direita", Some(Set::Fly), 1, "Vira o nariz para a direita."),
    pad!("Atirar", Some(Set::Fly), 5, "Dispara as armas da aeronave."),
    pad!("Trem de pouso", Some(Set::Fly), 8, "Recolhe e baixa o trem de pouso."),
    pad!("Sair da aeronave", Some(Set::Fly), 3, "Sai da aeronave."),
    pad!("Drone: subir", Some(Set::Drone), 7, "Sobe o drone. Drones tem botoes proprios."),
    pad!("Drone: descer", Some(Set::Drone), 6, "Desce o drone. Drones tem botoes proprios."),
    pad!("Acelerar", Some(Set::Boat), 7, "Acelera o barco."),
    pad!("Frear", Some(Set::Boat), 6, "Freia o barco."),
    pad!("Pulo do barco", Some(Set::Boat), 2, "Pula com o barco."),
    pad!("Buzina", Some(Set::Boat), 8, "A buzina do barco."),
    pad!("Atirar do barco", Some(Set::Boat), 5, "Atira do barco."),
    pad!("Olhar para tras", Some(Set::Boat), 9, "Olha para tras no barco."),
    pad!("Sair do barco", Some(Set::Boat), 3, "Sai do barco."),
    pad!("Nadar mais rapido", Some(Set::Foot), 0, "Nada mais rapido. E o mesmo botao de Correr / Confirmar."),
    pad!("Telefone", None, 10, "Abre o telefone. Sobe nos menus. A pe e nos veiculos."),
    pad!("Navegacao rapida", None, 11, "Segure para a navegacao rapida. A pe e nos veiculos."),
    pad!("Mapa", None, 15, "Abre o mapa. A pe e nos veiculos."),
    pad!("Menu de pausa", None, 14, "Abre o menu de pausa. A pe e nos veiculos."),
];

#[derive(Clone, Copy, Debug)]
pub(super) struct Words {
    pub label: &'static str,
    pub about: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind { Stepper, Switch, Slider, Fixed }

struct Entry {
    words: Words,
    kind: Kind,
    visible: fn(&dyn Fn(&str) -> f64) -> bool,
    descending: bool,
}

const fn row(label: &'static str, about: &'static str) -> Entry {
    Entry { words: Words { label, about }, kind: Kind::Stepper, visible: |_| true, descending: false }
}

impl Entry {
    const fn when(mut self, visible: fn(&dyn Fn(&str) -> f64) -> bool) -> Self {
        self.visible = visible;
        self
    }

    const fn slider(mut self) -> Self {
        self.kind = Kind::Slider;
        self
    }

    const fn reverse(mut self) -> Self {
        self.descending = true;
        self
    }
}

// Keep each key in one place, both for the ordered group and for lookup by key.
macro_rules! options {
    ($($group:ident($title:literal) { $($key:literal => $row:expr,)+ })+) => {
        $(const $group: Group = group($title, &[$(Item::Option($key)),+]);)+

        fn entry(key: &str) -> Option<Entry> {
            match key {
                $($($key => Some(const { $row }),)+)+
                _ => None,
            }
        }
    };
}

options! {
    IMAGE("Qualidade da imagem") {
        "upscaler" => row("Upscaler",
            "Monta uma imagem nitida a partir de menos pixels. TAAU e o do proprio jogo. O DLSS precisa de uma \
             placa RTX."),
        "upscaler_mode" => row("Modo do upscaler",
            "Os modos mais baixos desenham menos pixels e dao mais FPS. Nativo desenha na resolucao cheia.")
            .when(|v| v("upscaler") > 0.0),
        "upscaler_sharpening" => row("Nitidez do upscaler",
            "Aumente para um detalhe mais vivo. Alto demais cria halos claros em volta das bordas.")
            .slider().when(|v| v("upscaler") > 0.0),
        "upscaler_sharpener" => row("Filtro de nitidez",
            "O jeito de dar nitidez a imagem do DLSS: RCAS (padrao), NIS ou CAS. Troca na hora.")
            .when(|v| v("upscaler") > 0.0 && v("upscaler_sharpening") > 0.0),
        "ray_reconstruction" => row("Ray Reconstruction",
            "Usa o DLSS para limpar o ruido dos reflexos e das sombras de ray tracing. Gasta mais VRAM."),
        "raw_reflections" => row("Reflexos detalhados",
            "Reflexos mais nitidos e completos, sobretudo na agua. Custa alguns FPS. Precisa do DLSS com Ray \
             Reconstruction, que ficam ligados junto. Se falhar, quase tudo isso so sai ao reiniciar.")
            .when(|v| v("upscaler") == 1.0 && v("ray_reconstruction") > 0.0),
    }
    SMOOTHNESS("Suavidade e resposta") {
        "frame_generation" => row("Geracao de quadros",
            "Cria quadros entre os do jogo para um movimento mais suave. Precisa do DLSS. Soma atraso ao \
             controle: ligue quando o jogo ja passa de 40 FPS."),
        "frame_generator" => row("Gerador de quadros",
            "O DLSS gera quadros nas RTX 40 e 50. Nas RTX 20 e 30 ele precisa do desbloqueio ou do DLSS INT8, no \
             launcher.")
            .when(|v| v("frame_generation") > 0.0),
        "fg_hud_sharp" => row("HUD nitido com FG",
            "Ligado: o HUD fica nitido nos quadros gerados, mas borra quando a camera se move. Desligado (padrao): o HUD \
             vai por cima deles, um quadro atrasado.")
            .when(|v| v("frame_generation") > 0.0),
        "reflex" => row("NVIDIA Reflex",
            "Faz o jogo responder mais rapido ao seu comando. Reforco tambem mantem o clock da placa alto, o que \
             gasta mais energia."),
        "frame_warp" => row("Reflex Frame Warp",
            "Experimental. Desloca cada quadro para a sua mira mais recente. Precisa de RTX e do DLSS. Funciona \
             com a geracao de quadros do DLSS ou com ela desligada."),
        "frame_pacing" => row("Ritmo de quadros suave",
            "Mantem os quadros igualmente espacados quando o jogo roda abaixo do limite. Pode somar um pouco de \
             atraso ao controle."),
    }
    DETAIL("Detalhe") {
        "texture_detail" => row("Qualidade das texturas",
            "Reduza esta primeiro se faltar VRAM. Cada passo para baixo corta pela metade a resolucao das \
             texturas transmitidas.")
            .reverse(),
        "texture_sharpness" => row("Nitidez das texturas",
            "Nitida mantem o detalhe fino ao ampliar. Escolha Suave se grades metalicas ou tecido piscam. \
             Vale depois de reiniciar.")
            .reverse(),
        "anisotropic_filtering" => row("Filtragem anisotropica 16x",
            "Mantem ruas, pisos e paredes nitidos vistos de raspao. Desligado usa os niveis menores do jogo. Vale \
             depois de reiniciar, e alguns shaders sao refeitos."),
        "full_reflections" => row("Reflexos em detalhe total",
            "Os reflexos na agua e no vidro ficam mais nitidos. Custa alguns FPS. Vale depois de reiniciar."),
        "draw_scale" => row("Escala de distancia de desenho",
            "Ate onde objetos e grama mantem o detalhe. Abaixo de 100%, o jogo tambem esconde mais objetos \
             pequenos.")
            .slider(),
        "crowd_density" => row("Densidade de pessoas",
            "Menos pedestres aliviam o processador em areas cheias.").slider(),
        "traffic_density" => row("Densidade de trafego",
            "Menos veiculos na rua e estacionados aliviam o processador em areas cheias.").slider(),
    }
    EFFECTS("Efeitos") {
        "motion_blur" => row("Desfoque de movimento", "Borra o que se move rapido."),
        "depth_of_field" => row("Profundidade de campo",
            "Borra o que esta fora do foco da camera, quase sempre nas cenas."),
        "color_filter" => row("Filtro de cor",
            "Reduz o amarelado da imagem. 0% deixa como esta; 100% da a correcao mais forte.").slider(),
        "vignette" => row("Vinheta", "Escurece os cantos da tela."),
        "aim_vignette" => row("Vinheta de mira e velocidade", "Escurece os cantos quando voce mira ou dirige rapido."),
        "dark_edges" => row("Bordas escuras da tela",
            "Escurece as bordas da imagem. Se aparecerem blocos quadrados com isto desligado, ligue de novo."),
        "heat_haze" => row("Bruma de calor", "O ar tremulando sobre ruas e motores quentes."),
        "rain_fix" => row("Correcao de chuva",
            "Traz de volta a chuva que falta no modo livre. Missoes e cenas mantem a chuva delas."),
    }
    EXPERIMENTAL("Experimental") {
        "neural_rendering" => row("Renderizacao Neural (DLSS 5)",
            "Iluminacao do DLSS 5 para placas RTX. Precisa do Windows e do DLSS ligado. Usa muita placa e muita \
             VRAM. Instale antes os arquivos em Sistema, no launcher."),
        "neural_rendering_scale" => row("Escala do DLSS 5",
            "Valores menores aliviam a placa e suavizam o detalhe fino. A resolucao da tela nao muda.")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_passes" => row("Passadas da Renderizacao Neural",
            "Passadas extras custam tempo de placa e VRAM. Placas com 8 GB ou pouca memoria livre rodam em 1x \
             mesmo que voce escolha 2x ou 3x.")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_style" => row("Estilo da Renderizacao Neural",
            "Natural mantem a exposicao e as cores do jogo. Padrao e Cinematografico dao mais contraste e \
             escurecem as sombras.")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_strength" => row("Forca da Renderizacao Neural",
            "Mistura a imagem do DLSS 5 com a do proprio jogo em luz linear. Valores menores mantem mais da \
             iluminacao original.")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_detail" => row("Detalhe da Renderizacao Neural",
            "Detalhe fino de superficie e microcontraste que o DLSS 5 acrescenta. Valores menores dao menos \
             nitidez sem baixar a resolucao.")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_local_tone" => row("Tom local do DLSS 5",
            "Forca do contraste local que o DLSS 5 aplica (padrao 0%). Muda na hora, sem recriar o modelo.")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_skin_detail" => row("Pele no DLSS 5",
            "Forca do detalhe na pele: Automatico segue o modelo, ou escolha de 0% a 100%. Muda na hora, sem \
             recriar o modelo.")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_auto_mask" => row("Mascara do DLSS 5",
            "Deixa o DLSS 5 separar sozinho os personagens e o primeiro plano (ligado por padrao). Muda na hora.")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_preset" => row("Preset da Renderizacao Neural",
            "Variante do modelo: Automatico deixa o driver escolher, A e a principal e B e a mais leve e rapida.")
            .when(|v| v("neural_rendering") > 0.0),
    }
    SCREEN("Tela") {
        "display_mode" => row("Modo de janela", "Alt+Enter alterna entre os dois durante o jogo."),
        "resolution" => row("Resolucao", "O jogo define isto uma vez, ao abrir. Mude no launcher antes de jogar."),
        "frame_rate" => row("Limite de quadros",
            "Um limite menor e estavel pode parecer mais suave que uma taxa maior que fica oscilando."),
    }
    BRIGHTNESS("Brilho e HDR") {
        "gamma" => row("Gama", "Valores maiores ficam mais escuros.").slider().when(|v| v("hdr") == 0.0),
        "hdr" => row("HDR", "Ligue antes o HDR nas configuracoes de video do Windows."),
        "hdr_peak_brightness" => row("Brilho de pico do HDR",
            "Coloque o brilho maximo do seu monitor. Alto demais pode deixar os claros em branco chapado.")
            .slider().when(|v| v("hdr") > 0.0),
        "hdr_brightness" => row("Brilho do HDR", "Brilho geral da imagem no HDR.").slider().when(|v| v("hdr") > 0.0),
        "hdr_black_level" => row("Nivel de preto do HDR",
            "Reduza para pretos mais profundos. Aumente se as areas escuras perderem detalhe.")
            .slider().when(|v| v("hdr") > 0.0),
        "hdr_paper_white" => row("Brilho do HUD em HDR", "Brilho do HUD, dos menus e destes paineis.")
            .slider().when(|v| v("hdr") > 0.0),
        "hdr_tonemap" => row("Curva de tons do HDR",
            "Enrola os altos claros no que o painel mostra. Sem curva, tudo acima do painel vira branco chapado. \
             ACES mantem contraste e cor; Reinhard nunca corta.")
            .when(|v| v("hdr") > 0.0),
        "hdr_tonemap_peak" => row("Teto da curva de tons",
            "O ponto mais claro que a curva deixa a imagem alcancar. Ponha o pico do seu painel.")
            .slider().when(|v| v("hdr") > 0.0 && v("hdr_tonemap") > 0.0),
    }
    CAMERA("Camera") {
        "first_person" => row("Visao em primeira pessoa",
            "Mostra a visao do personagem a pe e nos veiculos. So na versao 1.0.2.1 do jogo."),
        "first_person_fov" => row("Campo de visao (1a pessoa)",
            "A largura da visao, medida na horizontal em 16:9. O zoom continua funcionando.")
            .slider().when(|v| v("first_person") > 0.0),
    }
    OVERLAYS("Paineis na tela") {
        "menu_key" => row("Tecla do menu de ajustes", "Abre ou fecha os ajustes. Restaurar volta para o F10."),
        "first_person_key" => row("Tecla da primeira pessoa", "Escolha Desligado para liberar o F7 para outra acao."),
        "perf_overlay" => row("Painel de desempenho",
            "Mostra um painel compacto de FPS ou as estatisticas completas de desempenho."),
        "panel_scale" => row("Tamanho do painel de desempenho",
            "Tamanho do painel de desempenho. Os tamanhos grandes encolhem para caber na tela.").slider(),
        "panel_key" => row("Tecla do painel de desempenho",
            "Alterna o painel entre Desligado, Simples e Completo. Escolha Desligado para desativar o atalho."),
        "panel_position" => row("Posicao do painel de desempenho",
            "Em que canto da tela o painel de desempenho aparece."),
        "menu_scale" => row("Tamanho do menu de ajustes",
            "Muda o tamanho deste menu e do texto dele. O menu continua no centro.").slider(),
        "overlay_opacity" => row("Opacidade dos paineis",
            "Valores menores deixam ver mais do jogo atras do painel, dos ajustes e dos avisos. O texto continua \
             solido.").slider(),
        "perf_alerts" => row("Avisos de desempenho",
            "Automatico avisa quando VRAM, memoria ou shaders derrubam o FPS. Sempre mostra no topo da tela o que \
             esta segurando o FPS."),
    }
    ACHIEVEMENTS("Conquistas") {
        "achievements" => row("Conquistas",
            "Guarda suas conquistas no PC e avisa com som quando uma e desbloqueada. Silenciosas so guarda, sem \
             aviso nem som."),
        "achievement_volume" => row("Volume do som",
            "Mude para ouvir o som. Para usar outro, coloque um arquivo achievement-sound.wav na pasta data.")
            .slider().when(|v| v("achievements") > 1.0),
    }
    CONTROLLER("Controle") {
        "left_stick_sensitivity" => row("Sensibilidade do analogico esq.",
            "Abaixo de 100% tambem reduz a velocidade e a direcao com o analogico todo empurrado.").slider(),
        "left_stick_curve" => row("Curva do analogico esquerdo",
            "Quadratica da mais controle fino perto do centro do analogico."),
        "right_stick_sensitivity" => row("Sensibilidade do analogico dir.",
            "Abaixo de 100% tambem reduz a velocidade maxima de giro da camera.").slider(),
        "right_stick_curve" => row("Curva do analogico direito",
            "Quadratica da mais controle fino perto do centro do analogico."),
    }
    RENDERING("Renderizacao") {
        "scaling_mode" => row("Escala de render", "Resolucao em que o jogo desenha quando o upscaler e o TAAU.")
            .slider().when(|v| v("upscaler") == 0.0),
        "taa" => row("Antisserrilhado temporal",
            "Suaviza as bordas serrilhadas misturando varios quadros. Coloque 0 para desligar."),
        "motion_blur_limit" => row("Limite do desfoque de movimento", "O rastro mais longo que o desfoque pode fazer.")
            .when(|v| v("motion_blur") > 0.0),
        "motion_blur_scale" => row("Escala do desfoque de movimento", "A forca do desfoque.")
            .when(|v| v("motion_blur") > 0.0),
        "frame_warp_reach" => row("Alcance do Frame Warp",
            "O maximo que o Frame Warp gira a visao em um quadro. Acima de 1.9° as bordas da tela podem borrar.")
            .when(|v| v("frame_warp") > 0.0),
        "sync_interval" => row("Intervalo de sincronia",
            "Quantas atualizacoes da tela cada quadro dura. So define a taxa de quadros quando o limite do jogo e \
             zero."),
    }
    SHADOWS("Sombras e ray tracing") {
        "directional_shadow_quality" => row("Sombras do sol", "Qualidade das sombras do sol."),
        "local_shadow_quality" => row("Sombras das luzes locais", "Qualidade das sombras das luzes proximas."),
        "rt_directional_shadows" => row("Sombras do sol em ray tracing",
            "Qualidade das sombras do sol feitas com ray tracing."),
        "rt_local_shadows" => row("Sombras locais em ray tracing",
            "Qualidade das sombras das luzes proximas feitas com ray tracing."),
        "rt_lod_light_shadows" => row("Luzes distantes em ray tracing",
            "Usa ray tracing nas sombras das luzes distantes."),
        "rt_dynamic_shadows" => row("Sombras moveis em ray tracing",
            "Usa ray tracing nas sombras de objetos em movimento."),
        "bvh_quality" => row("Detalhe do ray tracing",
            "Qualidade das estruturas que o jogo usa para tracar raios pela cena."),
        "directional_screen_space_shadow_quality" => row("Sombras do sol na tela",
            "Qualidade das sombras do sol calculadas a partir do que aparece na tela."),
        "world_height_shadow_quality" => row("Sombras do terreno",
            "Qualidade das sombras calculadas pela altura do terreno."),
        "shadow_alpha_shadow_quality" => row("Sombras de transparencias",
            "Qualidade das sombras de superficies transparentes."),
        "shadow_alpha_tinted_shadows" => row("Sombras coloridas",
            "Deixa as superficies transparentes colorirem as sombras delas."),
        "shadow_grass_shadows" => row("Sombras da grama", "Qualidade das sombras da grama."),
        "shadow_long_shadows" => row("Sombras longas", "Deixa os objetos fazerem sombras longas."),
        "shadow_particle_shadows" => row("Sombras das particulas", "Deixa as particulas fazerem sombra."),
        "shadow_soft_shadows" => row("Sombras suaves", "Qualidade das bordas suaves das sombras."),
    }
    LIGHTING("Iluminacao e nevoa") {
        "global_illumination_quality" => row("Iluminacao global", "Qualidade da luz que rebate nas superficies."),
        "volumetrics_quality" => row("Nevoa e feixes de luz", "Qualidade de efeitos como nevoa e feixes de luz."),
        "lighting_quality" => row("Iluminacao", "Qualidade da iluminacao da cena."),
        "volumetrics_lighting_quality" => row("Iluminacao da nevoa",
            "Qualidade da luz na nevoa e em outros efeitos no ar."),
        "volumetrics_raymarch_resolution_unclamped" => row("Nevoa sem limite de resolucao",
            "Tira o limite de resolucao ao tracar a luz na nevoa e em efeitos parecidos."),
        "alpha_transmission" => row("Luz por superficies finas",
            "Qualidade da luz que atravessa folhas, tecidos e outras superficies finas."),
        "subsurface_scatter_quality" => row("Luz sob a pele",
            "Qualidade da luz espalhada logo abaixo de superficies como a pele."),
        "lens_flares_screen_res_div_exponent" => row("Resolucao do reflexo de lente",
            "Resolucao dos reflexos de lente, como fracao do tamanho da tela.").reverse(),
        "timecycle_quality" => row("Hora do dia", "Qualidade da luz e de outros efeitos que mudam com a hora do dia."),
    }
    WATER("Agua e reflexos") {
        "water_quality" => row("Agua", "Qualidade da agua da cena."),
        "reflection_quality" => row("Reflexos", "Qualidade dos reflexos."),
        "mirror_quality" => row("Espelhos", "Qualidade dos reflexos nos espelhos."),
        "water_lighting_quality" => row("Iluminacao da agua", "Qualidade da luz na agua."),
        "water_reflection_res_x" => row("Largura do reflexo na agua", "Largura do reflexo na agua, em pixels."),
        "water_reflection_res_y" => row("Altura do reflexo na agua", "Altura do reflexo na agua, em pixels."),
        "water_reflection_ssr" => row("Reflexos da tela na agua",
            "Usa o que aparece na tela para desenhar os reflexos na agua."),
        "water_simulation_quality" => row("Movimento da agua", "Qualidade da simulacao da agua."),
        "water_surface_wave_sim_quality" => row("Ondas da superficie", "Qualidade das ondas na superficie da agua."),
        "water_tessellation_quality" => row("Detalhe da superficie da agua",
            "O quanto o jogo divide a superficie da agua em partes menores."),
        "ssro_sample_count" => row("Amostras de reflexo e sombreamento",
            "Quantas amostras da tela o jogo usa para os reflexos e para o sombreado onde a luz nao chega."),
    }
    TEXTURES("Texturas e distancia") {
        "grass_lod" => row("Distancia da grama", "Ate onde a grama mantem o detalhe.").slider(),
        "lod_scale" => row("Distancia dos objetos", "Ate onde os objetos mantem o detalhe.").slider(),
        "tex_lod_scale_global" => row("Distancia das texturas", "Ate onde as texturas mantem o detalhe.").slider(),
        "tex_lod_scale_mat_high" => row("Texturas: material detalhado",
            "Ate onde as texturas de materiais de detalhe alto mantem o detalhe.").slider(),
        "tex_lod_scale_mat_med" => row("Texturas: material medio",
            "Ate onde as texturas de materiais de detalhe medio mantem o detalhe.").slider(),
        "tex_lod_scale_mat_low" => row("Texturas: material simples",
            "Ate onde as texturas de materiais de detalhe baixo mantem o detalhe.").slider(),
        "tex_lod_scale_buildings" => row("Texturas: predios",
            "Ate onde as texturas dos predios mantem o detalhe.").slider(),
        "tex_lod_scale_objects" => row("Texturas: objetos",
            "Ate onde as texturas dos objetos mantem o detalhe.").slider(),
        "tex_lod_scale_hd" => row("Texturas: modelos detalhados",
            "Ate onde as texturas de modelos de detalhe alto mantem o detalhe.").slider(),
        "tex_lod_scale_orphan_hd" => row("Texturas: modelos avulsos",
            "Ate onde as texturas mantem o detalhe em modelos detalhados que nao tem um modelo pai.").slider(),
        "tex_lod_scale_lod" => row("Texturas: modelos distantes",
            "Ate onde as texturas de modelos distantes mantem o detalhe.").slider(),
        "tex_lod_scale_slod1" => row("Texturas: bem longe, nivel 1",
            "Ate onde as texturas mantem o detalhe no primeiro nivel dos modelos bem distantes.").slider(),
        "tex_lod_scale_slod2" => row("Texturas: bem longe, nivel 2",
            "Ate onde as texturas mantem o detalhe no segundo nivel dos modelos bem distantes.").slider(),
        "tex_lod_scale_slod3" => row("Texturas: bem longe, nivel 3",
            "Ate onde as texturas mantem o detalhe no terceiro nivel dos modelos bem distantes.").slider(),
        "tex_lod_scale_slod4" => row("Texturas: bem longe, nivel 4",
            "Ate onde as texturas mantem o detalhe no quarto nivel dos modelos bem distantes.").slider(),
        "texture_quality" => row("Qualidade de textura do motor",
            "Nenhuma parte conhecida do jogo le este ajuste de qualidade de textura."),
        "texture_streaming_quality" => row("Carregamento de texturas",
            "Qualidade do carregamento de texturas enquanto voce anda pelo mundo."),
        "max_tex_upgrades_per_frame" => row("Melhorias de textura por quadro",
            "Quantas texturas podem subir de nivel de detalhe em um quadro."),
        "manual_mip_bias" => row("Vies de detalhe das texturas",
            "Valores negativos deixam as texturas mais nitidas e os positivos, mais suaves.").reverse(),
        "decoration_resolution_shift" => row("Resolucao das decoracoes",
            "Resolucao das texturas de decoracao, como fracao do tamanho cheio.").reverse(),
        "small_cull_threshold" => row("Corte de objetos pequenos",
            "Objetos menores que isto somem, entao valores menores mantem mais objetos visiveis.").reverse(),
        "imposter_quality" => row("Substitutos distantes",
            "Qualidade das imagens planas que ficam no lugar de objetos distantes."),
        "sharpen_intensity" => row("Nitidez do motor",
            "Nenhuma parte conhecida do jogo le esta forca extra de nitidez.").slider(),
    }
    WORLD("Mundo, veiculos e pessoas") {
        "particle_quality" => row("Particulas", "Qualidade de particulas como fumaca, faiscas e poeira."),
        "tree_quality" => row("Arvores", "Qualidade das arvores da cena."),
        "vehicle_hd_count" => row("Veiculos em detalhe alto",
            "Quantos veiculos podem aparecer em detalhe alto ao mesmo tempo.").slider(),
        "vehicle_lod_bias" => row("Vies de detalhe dos veiculos",
            "Ajusta o nivel de detalhe que o jogo escolhe para os veiculos."),
        "vehicle_max_texture_quality" => row("Limite de textura: veiculos",
            "A maior qualidade de textura permitida nos veiculos."),
        "damage_models_enabled" => row("Modelos de dano", "Mostra o dano em veiculos e objetos."),
        "ped_max_texture_quality" => row("Limite de textura: pessoas",
            "A maior qualidade de textura permitida nas pessoas."),
        "ped_prop_max_texture_quality" => row("Limite de textura: acessorios",
            "A maior qualidade de textura permitida nos acessorios das pessoas."),
        "weapon_max_texture_quality" => row("Limite de textura: armas",
            "A maior qualidade de textura permitida nas armas."),
        "hair_gpu_memory_budget" => row("Memoria do cabelo", "Quanta memoria da placa o jogo reserva para o cabelo."),
        "hair_simulation_quality" => row("Movimento do cabelo", "Qualidade da simulacao do cabelo."),
        "fur_display_quality" => row("Pelos", "Qualidade dos pelos que o jogo desenha."),
        "tree_tessellation_enabled" => row("Geometria extra nas arvores",
            "Divide a superficie das arvores em partes menores para um detalhe mais fino."),
        "tessellation" => row("Detalhe das superficies", "O quanto o jogo divide as superficies em partes menores."),
        "pom_quality" => row("Relevo das superficies", "Qualidade do efeito que da profundidade a texturas planas."),
        "decal_quality" => row("Marcas nas superficies", "Qualidade das marcas aplicadas nas superficies."),
        "deepsurface_quality" => row("Neve, lama e areia",
            "Qualidade das superficies que mudam de forma, como neve, lama e areia."),
        "map_msaa" => row("Bordas suaves no mapa", "Usa varias amostras por pixel para suavizar as bordas do mapa."),
        "vrs_enabled" => row("Sombreamento variavel (VRS)",
            "Deixa a placa desenhar partes da imagem com niveis diferentes de detalhe."),
        "async_compute_enabled" => row("Computacao assincrona",
            "Deixa o jogo mandar calculos para uma fila separada da placa."),
        "transfer_queues_enabled" => row("Filas de transferencia",
            "Deixa o jogo usar filas separadas para mover dados."),
        "desired_fps" => row("Taxa de quadros desejada",
            "Nenhuma parte conhecida do jogo le este segundo ajuste de taxa de quadros."),
        "graphics_quality_preset" => row("Preset grafico do motor",
            "Nenhuma parte conhecida do jogo le este numero de preset grafico."),
    }
}

pub(super) fn words(key: &str) -> Words {
    if let Some(e) = entry(key) {
        return e.words;
    }
    match definitions().find(|s| s.key == key) {
        Some(s) => Words { label: s.label, about: s.about },
        None => Words { label: "", about: "" },
    }
}

pub(super) fn choice(key: &str, text: &'static str) -> Cow<'static, str> {
    Cow::Borrowed(match (key, text) {
        ("panel_key", "pageup") => "Page Up",
        ("controller_connection", "usb") => "USB",
        ("panel_key" | "menu_key" | "first_person_key", "off") => "Desligado",
        (key, "off") if key.starts_with("controller_edge_") => "Desligado",
        (key, _) if key.starts_with("controller_edge_") => return capital(text).into(),
        ("panel_key", "pagedown") => "Page Down",
        ("panel_key", "scrolllock") => "Scroll Lock",
        ("panel_key", "printscreen") => "Print Screen",
        ("panel_key" | "menu_key" | "first_person_key", name) => {
            let mut label = name.to_owned();
            label[..1].make_ascii_uppercase();
            return label.into();
        }
        ("panel_position", "top-left") => "Canto superior esquerdo",
        ("panel_position", "top-right") => "Canto superior direito",
        ("panel_position", "bottom-left") => "Canto inferior esquerdo",
        ("panel_position", "bottom-right") => "Canto inferior direito",
        ("upscaler", "off") => "TAAU",
        ("upscaler_sharpening", "1") => "1.0",
        ("texture_detail", "full") => "Cheio",
        ("texture_detail", "1 level down") => "Metade",
        ("texture_detail", "2 levels down") => "Um quarto",
        ("decoration_resolution_shift" | "lens_flares_screen_res_div_exponent", shift) => match shift {
            "0" => "Cheio",
            "1" => "Metade",
            "2" => "Um quarto",
            "3" => "1/8",
            "4" => "1/16",
            _ => shift,
        },
        ("controller_speaker", "on") => "So no controle",
        ("controller_speaker", "both") => "Controle e saida principal",
        ("resolution", _) => return text.replace('x', "×").into(),
        ("hdr_peak_brightness" | "hdr_paper_white" | "hdr_tonemap_peak", _) => {
            return format!("{text} nits").into();
        }
        ("hdr_tonemap", "off") => "Desligada",
        ("hdr_tonemap", "aces") => "ACES",
        ("hdr_tonemap", "reinhard") => "Reinhard",
        ("first_person_fov" | "frame_warp_reach", _) => return format!("{text}°").into(),
        (_, "dlss") => "DLSS",
        (_, "fsr") => "FSR",
        (_, "xess") => "XeSS",
        (_, "rcas") => "RCAS",
        (_, "cas") => "CAS",
        (_, "nis") => "NIS",
        ("achievements", "off") => "Desligadas",
        ("achievements", "silent") => "Silenciosas",
        ("achievements", "on") => "Ligadas",
        (_, "off") => "Desligado",
        (_, "on") => "Ligado",
        (_, "boost") => "Reforco",
        (_, "simple") => "Simples",
        (_, "full") => "Completo",
        ("texture_sharpness", "sharp") => "Nitida",
        ("texture_sharpness", "soft") => "Suave",
        ("texture_bias", "default") => "Do jogo",
        ("texture_bias", "nyquist") => "Nyquist",
        ("texture_bias", "crisp") => "Crisp",
        (_, "native") => "Nativo",
        (_, "ultra quality") => "Qualidade ultra",
        (_, "quality") => "Qualidade",
        (_, "balanced") => "Equilibrado",
        (_, "performance") => "Desempenho",
        (_, "ultra performance") => "Desempenho ultra",
        (_, "borderless") => "Sem borda",
        (_, "windowed") => "Em janela",
        ("neural_rendering_style", "natural") => "Natural",
        ("neural_rendering_style", "standard") => "Padrao",
        ("neural_rendering_style", "cinematic") => "Cinematografico",
        (_, "linear") => "Linear",
        (_, "quadratic") => "Quadratica",
        (_, "auto") => "Automatico",
        (_, "always") => "Sempre",
        (_, "low") => "Baixo",
        (_, "medium") => "Medio",
        (_, "high") => "Alto",
        (_, "ultra") => "Ultra",
        (key, _) if key.starts_with("controller_") => return capital(text).into(),
        _ => text,
    })
}

/// One of the DualSense's options, whose words are its definition's.
fn ours(def: &Setting) -> bool {
    def.page == Page::Controller
}

/// Numbers to slide along, at most one ("off") among them not one.
fn numbers(choices: &[Choice]) -> bool {
    let numbers = choices.iter().filter(|c| c.text.trim_end_matches('%').parse::<f64>().is_ok()).count();
    numbers >= 5 && numbers + 1 >= choices.len()
}

pub(super) fn kind(def: &Setting) -> Kind {
    match def.choices {
        _ if def.key == "resolution" => Kind::Fixed,
        choices if ours(def) && numbers(choices) => Kind::Slider,
        [a, b] if (a.text, b.text) == ("off", "on") => Kind::Switch,
        _ => entry(def.key).map_or(Kind::Stepper, |e| e.kind),
    }
}

pub(super) fn order(def: &Setting) -> Vec<usize> {
    let mut indices: Vec<_> = (0..def.choices.len()).collect();
    // Identifiers follow launcher order, not numeric magnitude.
    if matches!(def.key, "neural_rendering_style" | "panel_key" | "menu_key" | "first_person_key") {
        return indices;
    }
    indices.sort_unstable_by(|&a, &b| def.choices[a].value.total_cmp(&def.choices[b].value));
    if entry(def.key).is_some_and(|e| e.descending) {
        indices.reverse();
    }
    // The game encodes full resolution as zero, before all the fractions.
    if def.key == "scaling_mode" {
        indices.rotate_left(1);
    }
    indices
}

pub(super) fn relevant(key: &str, value: &dyn Fn(&str) -> f64) -> bool {
    entry(key).is_none_or(|e| (e.visible)(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::controls;

    /// Kept out of F10 on purpose: it writes what `texture_sharpness` writes, so
    /// only `settings.ini` and `LARP_TEXTURE_BIAS` set it.
    const NOT_IN_F10: &[&str] = &["texture_bias"];

    /// Every setting and control there is.
    fn all() -> Vec<Item> {
        let mut all: Vec<_> = definitions()
            .filter(|s| !NOT_IN_F10.contains(&s.key))
            .filter(|s| (!s.at_launch() && !s.ini_only()) || s.key == "resolution")
            .filter(|s| !s.key.starts_with("controller_remap_"))
            .map(|s| Item::Option(s.key))
            .collect();
        all.extend((0..PAD_ACTIONS.len() as u8).chain([RESET_BUTTONS]).map(Item::Pad));
        all.extend([
            Id::AimSensitivity, Id::StickSensitivity, Id::InvertY, Id::SprintMode, Id::KeyboardDriving,
            Id::VehicleAutoCenter, Id::GasRamp, Id::NativeActions, Id::AircraftBumperYaw, Id::AircraftTenkeyless,
            Id::WheelWeaponSwitch, Id::AutoPadLayout,
            Id::PromptStyle, Id::ResetDefaults,
        ].map(Item::Control));
        all.extend((0..mnk::CONTROLS.len()).map(|i| Item::Control(Id::Bind(i))));
        all
    }

    #[test]
    fn every_setting_and_control_appears_once_with_short_distinct_copy() {
        let mut expected = all();
        for tab in Tab::ALL {
            let mut in_tab = std::collections::HashSet::new();
            for group in groups(tab) {
                // Look behind, say, is a row on foot and one in each vehicle.
                let mut in_group = std::collections::HashSet::new();
                for &item in group.items {
                    let at = expected.iter().position(|&i| i == item)
                        .unwrap_or_else(|| panic!("unknown or repeated row {item:?} in {tab:?}"));
                    expected.swap_remove(at);
                    let (label, about) = match item {
                        Item::Option(key) => {
                            let w = words(key);
                            (w.label, w.about)
                        }
                        Item::Control(id) => controls::words(id),
                        Item::Pad(at) => {
                            let w = pad_words(at);
                            (w.label, w.about)
                        }
                    };
                    assert!((1..=34).contains(&label.chars().count()), "{tab:?}: {label}");
                    assert!((1..=200).contains(&about.chars().count()), "{label}: {about}");
                    let first = if matches!(item, Item::Pad(_)) { in_group.insert(label) } else { in_tab.insert(label) };
                    assert!(first, "duplicate {label} in {tab:?}: {}", group.title);
                }
            }
        }
        assert!(expected.is_empty(), "missing rows: {expected:?}");
    }

    /// One of the Controller tab's: what a button presses, or a DualSense
    /// Edge's back button.
    fn buttons(def: &Setting) -> bool {
        def.key.starts_with("controller_remap_") || def.key.starts_with("controller_edge_")
    }

    /// All the DualSense's settings are in the DualSense tab, after the
    /// Controller tab, and only there.
    #[test]
    fn the_dualsense_tab_holds_the_controller_settings() {
        let at = Tab::ALL.iter().position(|&t| t == Tab::DualSense).unwrap();
        assert_eq!(Tab::ALL[at - 1], Tab::Controller);
        let items: Vec<Item> = groups(Tab::DualSense).iter().flat_map(|g| g.items).copied().collect();
        let pads: Vec<&Setting> = definitions().filter(|d| d.page == Page::Controller && !buttons(d)).collect();
        assert_eq!(pads.len(), items.len());
        for def in pads {
            assert!(items.contains(&Item::Option(def.key)), "{}", def.key);
        }
        assert_eq!(groups(Tab::DualSense).iter().map(|g| g.title).collect::<Vec<_>>(), ["Controle", "Som e luz", "Touchpad"]);
    }

    /// What a PS4 controller has too says so, and nothing else does: read from
    /// the code that uses each. It has no adaptive triggers, speaker route or
    /// haptics here.
    #[test]
    fn the_settings_a_ps4_controller_can_use_say_so() {
        for def in definitions().filter(|d| d.page == Page::Controller && !buttons(d)) {
            let there = def.key == "controller_connection"
                || ["controller_light_bar", "controller_touchpad", "controller_swipe_"].iter().any(|start| def.key.starts_with(start));
            assert_eq!(def.about.contains("PS4"), there, "{}: {}", def.key, def.about);
        }
    }

    /// The Controller tab has every action and the Edge's buttons, after the key
    /// bindings: each action once in its set, and every set has some.
    #[test]
    fn the_controller_tab_holds_every_action_and_the_edges_buttons() {
        let at = Tab::ALL.iter().position(|&t| t == Tab::Controller).unwrap();
        assert_eq!(Tab::ALL[at - 1], Tab::KeyBindings);
        let items: Vec<Item> = groups(Tab::Controller).iter().flat_map(|g| g.items).copied().collect();
        let actions: Vec<Item> = items.iter().copied().filter(|i| matches!(i, Item::Pad(at) if *at != RESET_BUTTONS)).collect();
        assert_eq!(actions, (0..PAD_ACTIONS.len() as u8).map(Item::Pad).collect::<Vec<_>>());
        assert_eq!(items.last(), Some(&Item::Pad(RESET_BUTTONS)));
        let (buttons, edge): (Vec<&Setting>, Vec<&Setting>) = definitions()
            .filter(|d| d.page == larp_game::settings::Page::Controller && buttons(d))
            .partition(|d| d.key.starts_with("controller_remap_"));
        assert_eq!(buttons.len(), 16 * Set::ALL.len());
        assert_eq!(edge.len(), 4);
        for def in edge {
            assert!(items.contains(&Item::Option(def.key)), "{}", def.key);
            assert_eq!(kind(def), Kind::Stepper, "{}", def.key);
        }
        for set in Set::ALL {
            assert!(PAD_ACTIONS.iter().any(|a| a.set == Some(set)), "{set:?}");
        }
        for (at, a) in PAD_ACTIONS.iter().enumerate() {
            assert!(a.button < 16);
            let twice = PAD_ACTIONS[..at].iter().any(|b| b.set == a.set && b.button == a.button);
            assert_eq!(twice, a.words.label == "Nadar mais rapido", "{}", a.words.label);
        }
        // "Aircraft bumper yaw" moves an aircraft's yaw and fire, nothing else.
        let moved: Vec<_> = PAD_ACTIONS.iter().map(|a| (a, a.with_bumper_yaw()))
            .filter(|(a, b)| a.button != b.button).map(|(a, b)| (a.set, a.words.label, b.button)).collect();
        let fly = Some(Set::Fly);
        assert_eq!(moved, [(fly, "Girar para a esquerda", 4), (fly, "Girar para a direita", 5), (fly, "Atirar", 0)]);
        assert_eq!(groups(Tab::Controller).iter().map(|g| g.title).collect::<Vec<_>>(),
            ["A pe", "Combate", "Dirigindo", "Voando", "Barcos e natacao", "Telefone e menus", "DualSense Edge", "Padroes"]);
        assert_eq!(choice("controller_speaker", "on"), "So no controle");
        assert_eq!(choice("controller_speaker", "both"), "Controle e saida principal");
        assert_eq!(choice("controller_speaker", "off"), "Desligado");
        assert_eq!(choice("controller_edge_left_fn", "d-pad up"), "D-pad up");
        assert_eq!(choice("controller_edge_left_fn", "off"), "Desligado");
    }

    #[test]
    fn controls_match_the_actual_ranges() {
        for def in definitions() {
            if let [off, on] = def.choices && (off.text, on.text) == ("off", "on") {
                assert_eq!(kind(def), Kind::Switch, "{}", def.key);
            } else if def.choices.iter().all(|c| c.text.ends_with('%')) {
                assert_eq!(kind(def), Kind::Slider, "{}", def.key);
            }
        }
        let control = |key: &str| kind(definitions().find(|s| s.key == key).unwrap());
        assert_eq!(control("resolution"), Kind::Fixed);
        assert_eq!(control("rt_directional_shadows"), Kind::Stepper);
        assert_eq!(control("first_person_fov"), Kind::Slider);
        assert_eq!(choice("upscaler", "off"), "TAAU");
        assert_eq!(choice("hdr_paper_white", "150"), "150 nits");
        assert_eq!(choice("first_person_fov", "90"), "90°");
    }

    #[test]
    fn all_choices_are_reachable_and_right_increases_detail() {
        for def in definitions() {
            let mut indices = order(def);
            indices.sort_unstable();
            assert_eq!(indices, (0..def.choices.len()).collect::<Vec<_>>(), "{}", def.key);
        }
        let steps = |key: &str| {
            let def = definitions().find(|s| s.key == key).unwrap();
            order(def).into_iter().map(|i| choice(key, def.choices[i].text)).collect::<Vec<_>>()
        };
        assert_eq!(steps("texture_detail"), ["Um quarto", "Metade", "Cheio"]);
        assert_eq!(steps("texture_sharpness"), ["Desligado", "Suave", "Nitida"]);
        assert_eq!(steps("upscaler_mode"), [
            "Desempenho ultra", "Desempenho", "Equilibrado", "Qualidade", "Qualidade ultra", "Nativo",
        ]);
        assert_eq!(steps("neural_rendering_scale"), ["25%", "50%", "75%", "100%"]);
        assert_eq!(steps("neural_rendering_passes"), ["1x", "2x", "3x"]);
        assert_eq!(steps("neural_rendering_style"), ["Natural", "Padrao", "Cinematografico"]);
        assert_eq!(steps("neural_rendering_strength"), ["20%", "40%", "60%", "80%", "100%"]);
        assert_eq!(steps("neural_rendering_skin_detail"), ["Automatico", "0%", "25%", "50%", "75%", "100%"]);
        assert_eq!(steps("neural_rendering_auto_mask"), ["Desligado", "Ligado"]);
        assert_eq!(steps("panel_key"), [
            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F11", "F12", "Insert",
            "Home", "End", "Page Up", "Page Down", "Pause", "Scroll Lock", "Print Screen", "Desligado",
        ]);
        assert_eq!(steps("perf_alerts"), ["Desligado", "Automatico", "Sempre"]);
        assert_eq!(steps("display_mode"), ["Em janela", "Sem borda"]);
        let scales = steps("scaling_mode");
        assert_eq!(scales[0], "1/2");
        assert_eq!(scales.last().unwrap(), "1/1");
    }

    #[test]
    fn visibility_follows_effective_values() {
        for def in definitions().filter(|d| d.key.starts_with("neural_rendering_")) {
            assert!(!relevant(def.key, &|_| 0.0), "{}", def.key);
            assert!(relevant(def.key, &|key| if key == "neural_rendering" { 1.0 } else { 0.0 }), "{}", def.key);
        }
        for (key, parent, shown_when_on) in [
            ("upscaler_mode", "upscaler", true),
            ("upscaler_sharpening", "upscaler", true),
            ("scaling_mode", "upscaler", false),
            ("frame_generator", "frame_generation", true),
            ("fg_hud_sharp", "frame_generation", true),
            ("gamma", "hdr", false),
            ("hdr_peak_brightness", "hdr", true),
            ("hdr_brightness", "hdr", true),
            ("hdr_black_level", "hdr", true),
            ("hdr_paper_white", "hdr", true),
            ("hdr_tonemap", "hdr", true),
            ("first_person_fov", "first_person", true),
            ("motion_blur_limit", "motion_blur", true),
            ("motion_blur_scale", "motion_blur", true),
            ("frame_warp_reach", "frame_warp", true),
        ] {
            for value in [0.0, 1.0] {
                let shown = relevant(key, &|read| {
                    assert_eq!(read, parent, "{key}");
                    value
                });
                assert_eq!(shown, (value > 0.0) == shown_when_on, "{key} with {parent} = {value}");
            }
        }
        // Only DLSS has Ray Reconstruction, so other cards never see it.
        for upscaler in [0.0, 1.0, 2.0, 3.0] {
            for reconstruction in [0.0, 1.0] {
                let shown = relevant("raw_reflections", &|key| match key {
                    "upscaler" => upscaler,
                    "ray_reconstruction" => reconstruction,
                    _ => panic!("unexpected dependency {key}"),
                });
                assert_eq!(shown, upscaler == 1.0 && reconstruction == 1.0);
            }
        }
        for upscaler in [0.0, 1.0, 2.0, 3.0] {
            for strength in [0.0, 0.1] {
                let shown = relevant("upscaler_sharpener", &|key| match key {
                    "upscaler" => upscaler,
                    "upscaler_sharpening" => strength,
                    _ => panic!("unexpected dependency {key}"),
                });
                assert_eq!(shown, upscaler > 0.0 && strength > 0.0);
            }
        }
    }
}

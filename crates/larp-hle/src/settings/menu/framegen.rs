//! What F10 says about frame generation: whether the saved choice can run in
//! this session, the rate it is held to, and what the player can do instead.

use super::*;
use larp_gpu::dlssfg::{Backend, Blocked, Cap, DlssStack, Live};

pub(super) const MULTIPLIER: &str = "frame_generation";
pub(super) const GENERATOR: &str = "frame_generator";

/// The two rows as saved, a step still waiting to be saved included.
#[derive(Clone, Copy, Debug)]
struct Choice {
    /// 1 is off.
    rate: u32,
    /// `None` is Auto.
    saved: Option<Backend>,
    /// The generator this session was last told to use.
    run: Option<Backend>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Report {
    /// A warning beside the label.
    pub tag: Option<String>,
    /// For the information panel, before the description.
    pub notice: Option<String>,
    /// Instead of "Now", where the choice does not apply now.
    pub applies: Option<&'static str>,
    /// The choice has nothing to run on in this session.
    pub blocked: bool,
}

impl Report {
    fn blocked(tag: &str, applies: &'static str, notice: String) -> Self {
        Report { tag: Some(tag.into()), notice: Some(notice), applies: Some(applies), blocked: true }
    }
}

pub(super) fn report(s: &State, key: &str) -> Report {
    let Some(choice) = choice(s) else { return Report::default() };
    match key {
        MULTIPLIER => multiplier(&s.menu.frame_gen, choice),
        GENERATOR => generator(&s.menu.frame_gen, choice),
        _ => Report::default(),
    }
}

/// "Generating now" and "Ready now" for the information panel.
pub(super) fn facts(s: &State, key: &str) -> Vec<(String, String)> {
    if !matches!(key, MULTIPLIER | GENERATOR) {
        return Vec::new();
    }
    let live = &s.menu.frame_gen;
    let running = live.running.map_or_else(|| "Desligado".into(), |(b, rate)| format!("{} {rate}x", b.name()));
    let mut ready = live.ready().map(Backend::name).collect::<Vec<_>>().join(", ");
    if ready.is_empty() {
        ready = "Nenhum".into();
    }
    vec![("Gerando agora".into(), running), ("Pronto agora".into(), ready)]
}

/// Auto with the generator it resolves to in this session.
pub(super) fn auto_label(live: &Live) -> String {
    format!("Automatico ({})", live.auto.map_or("nenhum", Backend::name))
}

/// The generator's row stands on Auto.
pub(super) fn is_auto(s: &State, opt: &Opt) -> bool {
    opt.def.key == GENERATOR && saved(s, opt).is_none()
}

fn saved(s: &State, opt: &Opt) -> Option<f64> {
    let pick = s.menu.shown_index(Item::Option(opt.def.key)).or(opt.wanted);
    opt.env.as_ref().map(|e| e.1).or_else(|| pick.map(|i| opt.def.choices[i].value))
}

fn choice(s: &State) -> Option<Choice> {
    let generator = option(s, GENERATOR)?;
    let generated = saved(s, option(s, MULTIPLIER)?).unwrap_or(0.0);
    Some(Choice {
        rate: generated as u32 + 1,
        saved: saved(s, generator).and_then(Backend::from_setting),
        run: generator.written().and_then(Backend::from_setting),
    })
}

/// The generator this session uses for `c`.
fn in_session(live: &Live, c: Choice) -> Option<Backend> {
    if live.xess_presents() {
        return Some(Backend::Xess);
    }
    match c.saved {
        // XeSS waits for the next start. Until then the one before goes on.
        Some(Backend::Xess) => c.run.or(live.auto),
        saved => saved.or(live.auto),
    }
}

fn generator(live: &Live, c: Choice) -> Report {
    let Some(backend) = c.saved else {
        if live.xess_presents() && c.run.is_some() {
            let text = "O XeSS continua ligado ate voce reiniciar o jogo. Depois o Automatico escolhe o DLSS.";
            return Report::blocked("Precisa reiniciar", "Depois de reiniciar", text.into());
        }
        return if live.auto.is_none() { none(live) } else { loaded(live, c) };
    };
    match live.of(backend) {
        Ok(_) => loaded(live, c),
        Err(why) => blocked(live, backend, why),
    }
}

/// The session has the generator. Every one of them also needs the upscaler.
fn loaded(live: &Live, c: Choice) -> Report {
    if live.upscaling {
        let mut report = limit(live, c);
        if c.rate >= 2 && c.saved.is_none()
            && let Err(why @ (Blocked::Startup | Blocked::NeedsUnlock | Blocked::NotInstalled)) = live.of(Backend::Dlss)
        {
            let hint = if why == Blocked::NotInstalled {
                format!("O Automatico nao tem com o que gerar. {}", reason(Backend::Dlss, why))
            } else {
                "Para gerar quadros com o DLSS, confira os ajustes no launcher e reinicie o jogo.".into()
            };
            report.notice = Some(match report.notice {
                Some(limit) => format!("{limit} {hint}"),
                None => hint,
            });
        }
        return report;
    }
    Report::blocked(
        "Parado",
        "Com o upscaler ligado",
        "Ligue o DLSS em Upscaler. A geracao de quadros precisa dele.".into(),
    )
}

fn multiplier(live: &Live, c: Choice) -> Report {
    if c.rate < 2 {
        return Report::default();
    }
    let Some(backend) = in_session(live, c) else { return none(live) };
    if let Err(why) = live.of(backend) {
        return blocked(live, backend, why);
    }
    let mut report = loaded(live, c);
    if let Some(next) = c.saved.filter(|&saved| saved != backend)
        && report.notice.is_none()
    {
        let then = match live.of(next) {
            // A restart alone does not bring it, so do not promise it.
            Err(why) if !why.restart() => reason(next, why),
            _ => format!("Depois entra o {}.", next.name()),
        };
        report.notice = Some(format!("O {} segue em uso ate voce reiniciar o jogo. {then}", backend.name()));
    }
    report
}

/// The rate asked for against the rate the session's generator runs at.
fn limit(live: &Live, c: Choice) -> Report {
    let Some(backend) = in_session(live, c) else { return Report::default() };
    let Ok(Cap { most, known: true }) = live.of(backend) else { return Report::default() };
    if c.rate <= most {
        return Report::default();
    }
    let why = match (backend, live.dlss_stack) {
        (Backend::Xess, _) => format!("O XeSS vai ate {most}x nesta placa."),
        (Backend::Dlss, DlssStack::Native) if most == 2 => {
            "Nas RTX 40, 3x e 4x precisam do desbloqueio da geracao de quadros no launcher e de reiniciar.".into()
        }
        (Backend::Dlss, DlssStack::Int8) => format!("O DLSS INT8 vai ate {most}x nesta placa."),
        (Backend::Dlss, _) => format!("O DLSS vai ate {most}x nesta placa e neste driver."),
    };
    let runs = if live.running == Some((backend, most)) { "Ativo" } else { "Roda" };
    Report {
        tag: Some(format!("Maximo {most}x")),
        notice: Some(format!("{runs} em {most}x. {why}")),
        ..Report::default()
    }
}

/// Auto found nothing: say why for the generator this GPU would use.
fn none(live: &Live) -> Report {
    live.of(Backend::Dlss)
        .err()
        .map_or_else(Report::default, |why| blocked(live, Backend::Dlss, why))
}

/// Why `backend` cannot run, and the remedy.
fn reason(backend: Backend, why: Blocked) -> String {
    let name = backend.name();
    match why {
        Blocked::Startup => format!("O {name} so carrega quando o jogo abre. Reinicie o jogo para usar."),
        Blocked::XessChosen => format!("O XeSS foi escolhido quando o jogo abriu. Reinicie o jogo para usar o {name}."),
        Blocked::NeedsUnlock => format!(
            "O {name} nao foi carregado quando o jogo abriu. Nas RTX 20 e 30, ligue o desbloqueio da geracao de quadros \
             ou o DLSS INT8 no launcher e reinicie o jogo."
        ),
        Blocked::NotInstalled => {
            format!("A geracao de quadros {name} nao esta instalada. Instale em Sistema, no launcher, e reinicie o jogo.")
        }
        Blocked::RequiresNvidia => format!("O {name} precisa de uma placa NVIDIA RTX."),
        Blocked::Stopped => format!("O {name} parou depois de erros repetidos. Reinicie o jogo para tentar de novo."),
        Blocked::NoUpscaler => "Ligue o DLSS em Upscaler e reinicie o jogo.".into(),
        Blocked::GameBuild => "A geracao de quadros nao funciona nesta versao do jogo.".into(),
        Blocked::Unsupported(advice) => advice.into(),
    }
}

fn blocked(live: &Live, backend: Backend, why: Blocked) -> Report {
    let tag = match why {
        Blocked::NotInstalled => "Nao instalado",
        Blocked::RequiresNvidia => "So NVIDIA",
        _ if why.restart() => "Precisa reiniciar",
        _ => "Indisponivel",
    };
    let applies = if why.restart() { "Depois de reiniciar" } else { "Nao nesta sessao" };
    // What still works without leaving the game.
    let instead = match live.running {
        // Only a switch to or from XeSS leaves the generator before it on.
        Some((running, _)) if running != backend && [running, backend].contains(&Backend::Xess) => format!(" Ate la, o {} continua rodando.", running.name()),
        _ => live.ready().find(|&b| b != backend)
            .map_or_else(String::new, |b| format!(" Para gerar quadros agora, escolha o {}.", b.name())),
    };
    Report::blocked(tag, applies, reason(backend, why) + &instead)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: Cap = Cap { most: 2, known: true };
    const FOUR: Cap = Cap { most: 4, known: true };

    fn session(dlss: Result<Cap, Blocked>, xess: Result<Cap, Blocked>) -> Live {
        let generators = [dlss, xess];
        let auto = [Backend::Xess, Backend::Dlss].into_iter()
            .find(|&b| generators[b as usize].is_ok());
        Live { generators, auto, upscaling: true, ..Live::default() }
    }

    fn pick(rate: u32, saved: Option<Backend>) -> Choice {
        Choice { rate, saved, run: saved }
    }

    /// RTX 3070, frame generation off at launch, DLSS 2x to 4x picked in F10.
    #[test]
    fn dlss_that_was_not_loaded_never_looks_active() {
        let live = session(Err(Blocked::NeedsUnlock), Err(Blocked::Startup));
        for rate in 2..=4 {
            for report in [multiplier(&live, pick(rate, Some(Backend::Dlss))), generator(&live, pick(rate, Some(Backend::Dlss)))] {
                assert!(report.blocked);
                assert_eq!(report.tag.as_deref(), Some("Precisa reiniciar"));
                assert_eq!(report.applies, Some("Depois de reiniciar"));
                let notice = report.notice.unwrap();
                for part in ["desbloqueio da geracao de quadros", "DLSS INT8", "reinicie"] {
                    assert!(notice.contains(part), "{notice}");
                }
            }
        }
        assert_eq!(multiplier(&live, pick(1, Some(Backend::Dlss))), Report::default());
    }

    #[test]
    fn auto_without_a_generator_says_what_this_gpu_would_use() {
        let rtx = session(Err(Blocked::NeedsUnlock), Err(Blocked::NotInstalled));
        assert_eq!(auto_label(&rtx), "Automatico (nenhum)");
        for report in [multiplier(&rtx, pick(2, None)), generator(&rtx, pick(2, None))] {
            assert_eq!(report.tag.as_deref(), Some("Precisa reiniciar"));
            assert!(report.notice.unwrap().starts_with("O DLSS"));
        }
    }

    #[test]
    fn every_reason_names_a_remedy_and_never_applies_now() {
        for (why, tag, part) in [
            (Blocked::Startup, "Precisa reiniciar", "Reinicie o jogo"),
            (Blocked::XessChosen, "Precisa reiniciar", "XeSS foi escolhido"),
            (Blocked::NeedsUnlock, "Precisa reiniciar", "no launcher"),
            (Blocked::Stopped, "Precisa reiniciar", "erros"),
            (Blocked::NotInstalled, "Nao instalado", "Instale em"),
            (Blocked::RequiresNvidia, "So NVIDIA", "NVIDIA RTX"),
            (Blocked::NoUpscaler, "Indisponivel", "Upscaler"),
            (Blocked::GameBuild, "Indisponivel", "versao do jogo"),
            (Blocked::Unsupported("Atualize o driver."), "Indisponivel", "Atualize o driver."),
        ] {
            let live = session(Err(why), Err(Blocked::NotInstalled));
            for report in [multiplier(&live, pick(2, Some(Backend::Dlss))), generator(&live, pick(2, Some(Backend::Dlss)))] {
                assert!(report.blocked);
                assert_eq!(report.tag.as_deref(), Some(tag));
                let notice = report.notice.unwrap();
                assert!(notice.contains(part), "{notice}");
                assert_ne!(report.applies, None);
                assert_eq!(report.applies == Some("Depois de reiniciar"), why.restart());
            }
        }
    }

    #[test]
    fn a_rate_above_the_cap_says_what_really_runs() {
        let unlocked = session(Ok(FOUR), Err(Blocked::Startup));
        let native = session(Ok(TWO), Err(Blocked::Startup));
        for stack in [DlssStack::Native, DlssStack::Int8, DlssStack::Unlocker] {
            let live = Live { dlss_stack: stack, ..unlocked.clone() };
            assert_eq!(auto_label(&live), "Automatico (DLSS)");
            assert_eq!(multiplier(&live, pick(4, None)), Report::default());
        }
        for (live, stack, part) in [
            (&native, DlssStack::Native, "precisam do desbloqueio"),
            (&native, DlssStack::Int8, "O DLSS INT8 vai ate 2x"),
            (&native, DlssStack::Unlocker, "placa e neste driver"),
        ] {
            for rate in 2..=4 {
                for (running, says) in [(None, "Roda em 2x."), (Some((Backend::Dlss, 2)), "Ativo em 2x.")] {
                    let live = Live { dlss_stack: stack, running, ..live.clone() };
                    let report = multiplier(&live, pick(rate, Some(Backend::Dlss)));
                    assert_eq!(report.tag.as_deref(), (rate > 2).then_some("Maximo 2x"));
                    assert_eq!((report.blocked, report.applies), (false, None));
                    if let Some(notice) = &report.notice {
                        assert!(notice.starts_with(says) && notice.contains(part), "{notice}");
                    }
                    assert_eq!(generator(&live, pick(rate, Some(Backend::Dlss))), report);
                }
            }
        }
        // RTX 50 says 4x only after its first generated frame.
        let early = session(Ok(Cap { most: 2, known: false }), Err(Blocked::Startup));
        assert_eq!(multiplier(&early, pick(4, None)), Report::default());
    }

    #[test]
    fn xess_waits_for_a_start_while_dlss_goes_on() {
        let live = Live { running: Some((Backend::Dlss, 2)), ..session(Ok(TWO), Err(Blocked::Startup)) };
        let c = Choice { rate: 2, saved: Some(Backend::Xess), run: Some(Backend::Dlss) };
        let row = generator(&live, c);
        assert_eq!(row.tag.as_deref(), Some("Precisa reiniciar"));
        assert!(row.notice.unwrap().ends_with("Ate la, o DLSS continua rodando."));
        let rate = multiplier(&live, c);
        assert_eq!((rate.tag, rate.blocked), (None, false));
        assert_eq!(rate.notice.unwrap(), "O DLSS segue em uso ate voce reiniciar o jogo. Depois entra o XeSS.");

        // And the other way round, also back to Auto.
        let xess = Err(Blocked::XessChosen);
        let live = session(xess, Ok(TWO));
        assert_eq!(auto_label(&live), "Automatico (XeSS)");
        for saved in [Some(Backend::Dlss), None] {
            let c = Choice { rate: 2, saved, run: Some(Backend::Xess) };
            assert_eq!(generator(&live, c).tag.as_deref(), Some("Precisa reiniciar"));
            assert!(!multiplier(&live, c).blocked);
        }
        assert_eq!(generator(&live, pick(2, Some(Backend::Xess))), Report::default());
    }

    #[test]
    fn xess_that_is_not_installed_is_never_promised_for_the_next_start() {
        for (why, part) in [
            (Blocked::NotInstalled, "A geracao de quadros XeSS nao esta instalada. Instale em"),
            (Blocked::Unsupported("O XeSS nao iniciou."), "O XeSS nao iniciou."),
        ] {
            let live = session(Ok(TWO), Err(why));
            let c = Choice { rate: 2, saved: Some(Backend::Xess), run: Some(Backend::Dlss) };
            let notice = multiplier(&live, c).notice.unwrap();
            assert!(notice.starts_with("O DLSS segue em uso ate voce reiniciar o jogo.") && notice.contains(part), "{notice}");
            assert!(!notice.contains("Depois entra"), "{notice}");
        }
        // From XeSS back to a generator this PC does not have.
        let live = session(Err(Blocked::RequiresNvidia), Ok(TWO));
        let c = Choice { rate: 2, saved: Some(Backend::Dlss), run: Some(Backend::Xess) };
        assert!(multiplier(&live, c).notice.unwrap().contains("precisa de uma placa NVIDIA RTX"));
    }

    #[test]
    fn xess_started_at_2x_shows_its_maximum_when_a_higher_rate_is_picked() {
        let live = session(Err(Blocked::XessChosen), Ok(TWO));
        for rate in 2..=4 {
            let report = multiplier(&live, pick(rate, Some(Backend::Xess)));
            assert_eq!(report.tag.as_deref(), (rate > 2).then_some("Maximo 2x"));
        }
    }

    #[test]
    fn no_row_applies_now_without_an_upscaler() {
        let live = Live { upscaling: false, ..session(Ok(FOUR), Err(Blocked::Startup)) };
        for saved in [None, Some(Backend::Dlss)] {
            for report in [multiplier(&live, pick(2, saved)), generator(&live, pick(2, saved))] {
                assert!(report.blocked && report.notice.unwrap().contains("Upscaler"));
                assert_eq!((report.tag.as_deref(), report.applies), (Some("Parado"), Some("Com o upscaler ligado")));
            }
        }
        assert_eq!(live.ready().count(), 0);
        // A generator that is not loaded gives its own reason.
        let xess = generator(&live, Choice { rate: 2, saved: Some(Backend::Xess), run: Some(Backend::Dlss) });
        assert_eq!(xess.applies, Some("Depois de reiniciar"));
        assert_eq!(multiplier(&live, pick(1, None)), Report::default());
    }
}

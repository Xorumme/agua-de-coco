//! Programs that read a promoted root constant buffer where nothing bounds
//! the read.
//!
//! A root descriptor carries no size and D3D12 never checks it. The console
//! checks every read against its view's size and reads zero past it, and so
//! does the table path of an unpromoted translation. Through a root view, a
//! read at an offset the code computes returned what lies behind the view:
//! the constants of the frame's other draws, which change from frame to
//! frame, so the textures of the objects it drew flickered. Such a program
//! runs its unpromoted translation. The translator and its cache are as they
//! were: only these programs are translated again.
//!
//! Off unless asked for. About 6 % of the programs are concerned, but they
//! are the largest: translating them again takes most of the time of a whole
//! new cache. It is to be on with the next change of the translator, which
//! translates every program again anyway.
//!
//! Adapted from Tequila v0.5.0 (GPL-3.0-or-later).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use larp_shader::emit::HostShader;

use super::{Shader, Translated};

/// `1`/`on`/`true`/`yes` runs those programs unpromoted.
pub(crate) const ENV: &str = "LARP_PROMOTED_CBV_BOUNDS";

/// The most one D3D12 constant buffer view spans.
const ROOT_CBV_BYTES: u32 = 0x1_0000;

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        matches!(
            std::env::var(ENV).ok().as_deref().map(|v| v.trim().to_ascii_lowercase()).as_deref(),
            Some("1" | "on" | "true" | "yes")
        )
    })
}

/// The table and entry of the first promoted CBV read at a computed offset,
/// or past the 64 KiB a constant buffer view spans.
fn first(promoted: &[(u8, u8, u32)], reads: &[(u8, u32, u32, u32)]) -> Option<(u8, u32)> {
    promoted.iter().find_map(|&(_, slot, entry)| {
        // `constant_reads` names a view by its dword in the table, eight an entry.
        let dword = entry.checked_mul(8)?;
        let &(_, _, end, computed) = reads.iter().find(|r| (r.0, r.1) == (slot, dword))?;
        (computed > 0 || end > ROOT_CBV_BYTES).then_some((slot, entry))
    })
}

/// Whether `host` is to give way to its unpromoted translation.
fn unbounded(stage: &str, hash: &str, variant: &str, host: &HostShader) -> bool {
    static FOUND: AtomicU64 = AtomicU64::new(0);
    if !on() {
        return false;
    }
    let Some((table, entry)) = first(&host.promoted_cbvs, &host.constant_reads) else {
        return false;
    };
    if FOUND.fetch_add(1, Ordering::Relaxed) == 0 {
        tracing::info!(
            "promoted root CBVs: a program that reads one at offsets its code computes runs unpromoted ({ENV}=1)"
        );
    }
    tracing::debug!(
        stage, hash, variant, table, entry,
        "shader: a promoted root CBV is read where nothing bounds it; its unpromoted translation is used"
    );
    true
}

/// `done`, or `lean`'s translation where a root view of `done` bounds nothing
/// (kept if the other does not translate). Not for a program whose replacement
/// takes the translation's bindings.
pub(super) fn bounded(
    shader: &Shader,
    variant: &str,
    done: Result<Translated, String>,
    lean: impl FnOnce() -> Result<Translated, String>,
) -> Result<Translated, String> {
    match done {
        Ok(t) if unbounded(shader.stage, &shader.hash, variant, &t.host) => Ok(lean().unwrap_or(t)),
        done => done,
    }
}

/// [`bounded`] for the preparation ahead of the title, which works on the
/// host half alone.
pub(super) fn prepared(container: &[u8], hash: &str, host: HostShader) -> HostShader {
    let stage = crate::shader_replace::stage_name(host.stage).unwrap_or("");
    if unbounded(stage, hash, "preparation", &host) {
        return crate::shader_cache::host_shader_unpromoted(container).unwrap_or(host);
    }
    host
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_promoted_views_read_past_any_bound_are_named() {
        // Entry 3 of table 2 is the view at dword 24.
        assert_eq!(first(&[(128, 2, 0), (129, 2, 3)], &[(2, 0, 256, 0), (2, 24, 64, 2)]), Some((2, 3)));
        assert_eq!(first(&[(128, 2, 3)], &[(2, 24, ROOT_CBV_BYTES, 0)]), None);
        assert!(first(&[(128, 2, 3)], &[(2, 24, ROOT_CBV_BYTES + 16, 0)]).is_some());
        // Another view of the table, or the same entry of another table.
        assert_eq!(first(&[(128, 2, 3)], &[(2, 32, 16, 5), (1, 24, 16, 5)]), None);
        assert_eq!(first(&[(128, 2, 24)], &[(2, 24, 16, 5)]), None);
        assert_eq!(first(&[], &[(2, 24, 16, 5)]), None);
    }
}

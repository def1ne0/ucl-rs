use crate::core::{Diag, Edit, Fix};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FixStats {
    pub fixes_applied: usize,
    pub fixes_skipped: usize,
}

pub fn apply_fixes(src: &str, diags: &[Diag]) -> (String, FixStats) {
    let mut candidates: Vec<(usize, &Fix)> = diags
        .iter()
        .filter_map(|d| {
            let fix = d.fix.as_ref()?;
            let start = fix.edits
                .iter()
                .map(|e| e.range.0)
                .min()?;
            Some((start, fix))
        })
        .collect();
    candidates.sort_by_key(|(start, _)| *start);

    let mut kept: Vec<&Edit> = Vec::new();
    let mut stats = FixStats::default();

    'fixes: for (_, fix) in candidates {
        for e in &fix.edits {
            for k in &kept {
                let same_point_insert =
                    e.range.0 == e.range.1 &&
                    k.range.0 == k.range.1 &&
                    e.range.0 == k.range.0;

                let overlap = e.range.0 < k.range.1 && k.range.0 < e.range.1;

                if same_point_insert || overlap {
                    stats.fixes_skipped += 1;
                    continue 'fixes;
                }
            }
        }

        for e in &fix.edits {
            kept.push(e);
        }

        stats.fixes_applied += 1;
    }

    kept.sort_by_key(|e| (e.range.0, e.range.1));
    let mut out = String::with_capacity(src.len());
    let mut pos = 0usize;

    for e in kept {
        if e.range.1 > src.len() || e.range.0 > e.range.1 {
            continue;
        }

        out.push_str(&src[pos.min(e.range.0)..e.range.0]);
        out.push_str(&e.replace);
        pos = e.range.1;
    }

    out.push_str(&src[pos.min(src.len())..]);
    (out, stats)
}
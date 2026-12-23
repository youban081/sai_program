use crate::safety::format_bytes;
use crate::scanner::ScanEntry;

/// Renders a compact proportional bar breakdown (treemap-style text view) for terminal display.
pub fn render_size_breakdown(entries: &[ScanEntry], width: usize, max_rows: usize) -> Vec<String> {
    if entries.is_empty() || max_rows == 0 {
        return vec!["(no files to visualize)".to_string()];
    }

    let mut sorted: Vec<&ScanEntry> = entries.iter().collect();
    sorted.sort_by(|a, b| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.path.cmp(&b.path))
    });

    let total: u64 = sorted
        .iter()
        .fold(0u64, |acc, item| acc.saturating_add(item.size_bytes));
    if total == 0 {
        return vec!["(all matched files are 0 B)".to_string()];
    }

    let bar_width = width.clamp(12, 32);
    let show_other = sorted.len() > max_rows;
    let take_count = if show_other {
        max_rows.saturating_sub(1)
    } else {
        max_rows.min(sorted.len())
    };

    let mut lines = Vec::with_capacity(max_rows);
    let mut shown_bytes = 0u64;

    for entry in sorted.iter().take(take_count) {
        shown_bytes = shown_bytes.saturating_add(entry.size_bytes);
        let pct = entry.size_bytes as f64 / total as f64 * 100.0;
        let label = entry
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?");
        lines.push(format!(
            "{} {:>5.1}%  {:>10}  {}",
            proportion_bar(pct, bar_width),
            pct,
            format_bytes(entry.size_bytes),
            label
        ));
    }

    if show_other {
        let other_bytes = total.saturating_sub(shown_bytes);
        let pct = other_bytes as f64 / total as f64 * 100.0;
        let other_count = sorted.len().saturating_sub(take_count);
        lines.push(format!(
            "{} {:>5.1}%  {:>10}  [Other: {} file(s)]",
            proportion_bar(pct, bar_width),
            pct,
            format_bytes(other_bytes),
            other_count
        ));
    }

    lines
}

fn proportion_bar(percent: f64, width: usize) -> String {
    let clamped = percent.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * width as f64).round() as usize;
    let empty = width.saturating_sub(filled);
    format!("[{}{}]", "#".repeat(filled), ".".repeat(empty))
}

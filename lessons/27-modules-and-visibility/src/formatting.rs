//! Submodule `formatting` (`src/formatting.rs`), loaded by `pub mod formatting;` in `src/lib.rs`.

// `crate::` starts an absolute path from the root of the current library crate
// (`src/lib.rs`), letting `formatting` import `Item` from its sibling module
// `catalog`.
use crate::catalog::Item;

// Private helper: formatting cents into `$dollars.cents` is an internal detail.
fn format_dollars(cents: u32) -> String {
    let dollars = cents / 100;
    let remainder = cents % 100;
    format!("${dollars}.{remainder:02}")
}

pub fn format_receipt(items: &[Item]) -> String {
    let mut out = String::from("Receipt:\n");
    let mut grand_total = 0_u32;

    for item in items {
        let line_total = item.line_total_cents();
        grand_total += line_total;
        let line = format!(
            "- {} x{} @ {} = {}\n",
            item.name,
            item.quantity(),
            format_dollars(item.unit_price_cents()),
            format_dollars(line_total)
        );
        out.push_str(&line);
    }

    out.push_str(&format!("Total: {}", format_dollars(grand_total)));
    out
}

#[cfg(test)]
mod tests {
    use super::format_dollars;

    #[test]
    fn formats_cents_with_two_decimal_digits() {
        assert_eq!(format_dollars(0), "$0.00");
        assert_eq!(format_dollars(5), "$0.05");
        assert_eq!(format_dollars(1275), "$12.75");
    }
}

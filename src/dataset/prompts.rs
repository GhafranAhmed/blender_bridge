use super::parametric::{AssetSpec, FABRICS, METALS, WOODS};
use crate::schema::ObjectCategory;

fn size_adjective(spec: &AssetSpec) -> &'static str {
    match spec.category {
        ObjectCategory::Chair => if spec.width < 0.46 { "compact" } else if spec.width > 0.50 { "wide" } else { "standard" },
        ObjectCategory::Table => if spec.width < 1.25 { "small" } else if spec.width > 1.55 { "large" } else { "medium" },
        _ => if spec.height < 0.90 { "low" } else if spec.height > 1.12 { "tall" } else { "medium" },
    }
}

pub fn synthesize_english_prompt(spec: &AssetSpec, template_idx: usize) -> String {
    let wood = WOODS[spec.wood_idx].0.to_lowercase();
    let size = size_adjective(spec);

    match spec.category {
        ObjectCategory::Chair => {
            let fabric = FABRICS[spec.accent_idx % FABRICS.len()].0.to_lowercase();
            let seat_desc = if spec.has_cushion {
                format!("with a {} padded cushion", fabric)
            } else {
                "with a bare wooden seat".to_string()
            };
            match template_idx % 4 {
                0 => format!("a {} {} wooden chair {} and curved backrest", size, wood, seat_desc),
                1 => format!("low-poly {} chair crafted from {} wood {}", size, wood, seat_desc),
                2 => format!("minimalist {} dining chair {} and splayed legs", wood, seat_desc),
                _ => format!("generate a {} {} chair featuring angled legs and a curved back {}", size, wood, seat_desc),
            }
        }
        ObjectCategory::Table => match template_idx % 4 {
            0 => format!("a {} {} wooden dining table with tapered angled legs", size, wood),
            1 => format!("modern {} rectangular table made of {} wood", size, wood),
            2 => format!("clean {} {} table with beveled edges and four splayed legs", size, wood),
            _ => format!("create a {} {} wood table supported by four angled legs", size, wood),
        },
        _ => {
            let metal = METALS[spec.accent_idx % METALS.len()].0.to_lowercase();
            match template_idx % 4 {
                0 => format!("a {} {} wooden storage cabinet with two doors and {} handles", size, wood, metal),
                1 => format!("modern {} cabinet in {} wood featuring two shelves and {} hardware", size, wood, metal),
                2 => format!("double-door {} {} cabinet with {} vertical handles", size, wood, metal),
                _ => format!("build a {} {} wood cabinet with enclosed doors and {} pulls", size, wood, metal),
            }
        }
    }
}
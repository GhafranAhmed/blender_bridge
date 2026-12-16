use super::parametric::{AssetSpec, FABRICS, METALS, WOODS};
use crate::schema::ObjectCategory;

fn size_adjective(spec: &AssetSpec) -> &'static str {
    match spec.category {
        ObjectCategory::Chair => if spec.width < 0.46 { "compact" } else if spec.width > 0.53 { "wide" } else { "standard" },
        ObjectCategory::Table => if spec.width < 1.25 { "small" } else if spec.width > 1.55 { "large" } else { "medium" },
        _ => if spec.height < 0.90 { "low" } else if spec.height > 1.22 { "tall" } else { "medium" },
    }
}

pub fn synthesize_english_prompt(spec: &AssetSpec, template_idx: usize) -> String {
    let wood = WOODS[spec.wood_idx % WOODS.len()].0.to_lowercase();
    let size = size_adjective(spec);

    match spec.category {
        ObjectCategory::Chair => {
            let fabric = FABRICS[spec.accent_idx % FABRICS.len()].0.to_lowercase();
            let seat_desc = if spec.has_cushion {
                format!("with a {} padded cushion", fabric)
            } else {
                "with a bare wooden seat".to_string()
            };
            match spec.variant_idx {
                1 => match template_idx % 4 {
                    0 => format!("a {} {} wooden armchair {} and curved backrest", size, wood, seat_desc),
                    1 => format!("modern {} lounge chair with armrests in {} wood {}", size, wood, seat_desc),
                    2 => format!("ergonomic {} armchair featuring side armrests {}", wood, seat_desc),
                    _ => format!("build a {} {} armchair with wooden armrests and angled legs {}", size, wood, seat_desc),
                },
                2 => match template_idx % 4 {
                    0 => format!("a {} {} dining chair with side leg stretchers {}", size, wood, seat_desc),
                    1 => format!("reinforced {} wooden chair with support rails {}", wood, seat_desc),
                    2 => format!("classic {} chair with stretcher bars {}", size, wood),
                    _ => format!("generate a {} {} chair with lower stretcher rails {}", size, wood, seat_desc),
                },
                _ => match template_idx % 4 {
                    0 => format!("a {} {} wooden dining chair {} and curved backrest", size, wood, seat_desc),
                    1 => format!("low-poly {} chair crafted from {} wood {}", size, wood, seat_desc),
                    2 => format!("minimalist {} chair {} and splayed legs", wood, seat_desc),
                    _ => format!("create a {} {} chair featuring angled legs and curved back {}", size, wood, seat_desc),
                },
            }
        }
        ObjectCategory::Table => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a {} {} wooden coffee table with a lower storage shelf", size, wood),
                1 => format!("low {} living room table in {} wood with bottom shelf", size, wood),
                2 => format!("modern {} coffee table featuring straight legs and lower shelf", wood),
                _ => format!("build a {} {} coffee table with an undershelf", size, wood),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} {} trestle dining table with a central support beam", size, wood),
                1 => format!("heavy {} wooden table with lower trestle stretcher", wood),
                2 => format!("rectangular {} {} trestle table with angled legs", size, wood),
                _ => format!("create a {} {} wood trestle table with support beam", size, wood),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} wooden dining table with tapered angled legs", size, wood),
                1 => format!("modern {} rectangular table made of {} wood", size, wood),
                2 => format!("clean {} {} table with beveled edges and four splayed legs", size, wood),
                _ => format!("generate a {} {} wood table supported by four angled legs", size, wood),
            },
        },
        _ => {
            let metal = METALS[spec.accent_idx % METALS.len()].0.to_lowercase();
            match spec.variant_idx {
                1 => match template_idx % 4 {
                    0 => format!("a {} {} open wooden bookshelf with {} shelves", size, wood, spec.shelf_count),
                    1 => format!("tall {} bookcase in {} wood featuring {} open shelves", size, wood, spec.shelf_count),
                    2 => format!("open-front {} {} shelving unit with {} tiers", size, wood, spec.shelf_count),
                    _ => format!("build a {} {} wood bookshelf with {} shelves", size, wood, spec.shelf_count),
                },
                2 => match template_idx % 4 {
                    0 => format!("a {} {} chest of drawers with three drawers and {} pulls", size, wood, metal),
                    1 => format!("modern {} drawer chest in {} wood with {} handles", size, wood, metal),
                    2 => format!("three-drawer {} {} dresser with {} hardware", size, wood, metal),
                    _ => format!("create a {} {} wooden dresser with three stacked drawers and {} pulls", size, wood, metal),
                },
                _ => match template_idx % 4 {
                    0 => format!("a {} {} wooden storage cabinet with two doors and {} handles", size, wood, metal),
                    1 => format!("modern {} cabinet in {} wood featuring two doors and {} hardware", size, wood, metal),
                    2 => format!("double-door {} {} cabinet with {} vertical handles", size, wood, metal),
                    _ => format!("build a {} {} wood cabinet with enclosed doors and {} pulls", size, wood, metal),
                },
            }
        }
    }
}
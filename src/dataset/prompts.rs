use super::parametric::{AssetSpec, PartPrimitive, FABRICS, METALS, WOODS};
use crate::schema::ObjectCategory;

fn size_adjective(spec: &AssetSpec) -> &'static str {
    match spec.category {
        ObjectCategory::Chair => if spec.width < 0.46 { "compact" } else if spec.width > 0.53 { "wide" } else { "standard" },
        ObjectCategory::Table => if spec.width < 1.25 { "small" } else if spec.width > 1.55 { "large" } else { "medium" },
        _ => if spec.height < 0.55 { "compact" } else if spec.height > 1.15 { "tall" } else { "medium" },
    }
}

fn leg_shape_desc(prim: PartPrimitive) -> &'static str {
    match prim {
        PartPrimitive::Block => "square block legs",
        _ => "round cylindrical legs",
    }
}

pub fn synthesize_english_prompt(spec: &AssetSpec, template_idx: usize) -> String {
    let wood = WOODS[spec.wood_idx % WOODS.len()].0.to_lowercase();
    let metal = METALS[spec.accent_idx % METALS.len()].0.to_lowercase();
    let fabric = FABRICS[spec.accent_idx % FABRICS.len()].0.to_lowercase();
    let size = size_adjective(spec);
    let leg_desc = leg_shape_desc(spec.base_prim);

    match spec.category {
        ObjectCategory::Chair => {
            let seat_desc = if spec.has_cushion { format!("with a {} padded cushion", fabric) } else { "with a bare wooden seat".to_string() };
            match spec.variant_idx {
                1 => match template_idx % 4 {
                    0 => format!("a {} {} wooden armchair {} and {}", size, wood, seat_desc, leg_desc),
                    1 => format!("modern {} lounge chair with armrests in {} wood {} and {}", size, wood, seat_desc, leg_desc),
                    2 => format!("ergonomic {} armchair featuring side armrests {} and {}", wood, seat_desc, leg_desc),
                    _ => format!("build a {} {} armchair with wooden armrests {} and {}", size, wood, seat_desc, leg_desc),
                },
                2 => match template_idx % 4 {
                    0 => format!("a {} {} dining chair with side stretchers {} and {}", size, wood, seat_desc, leg_desc),
                    1 => format!("reinforced {} wooden chair with support rails {} and {}", wood, seat_desc, leg_desc),
                    2 => format!("classic {} chair with stretcher bars {} and {}", size, wood, leg_desc),
                    _ => format!("generate a {} {} chair with lower stretcher rails {} and {}", size, wood, seat_desc, leg_desc),
                },
                _ => match template_idx % 4 {
                    0 => format!("a {} {} wooden dining chair {} and {}", size, wood, seat_desc, leg_desc),
                    1 => format!("low-poly {} chair crafted from {} wood {} and {}", size, wood, seat_desc, leg_desc),
                    2 => format!("minimalist {} chair {} with {}", wood, seat_desc, leg_desc),
                    _ => format!("create a {} {} chair featuring curved back {} and {}", size, wood, seat_desc, leg_desc),
                },
            }
        }
        ObjectCategory::Table => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a {} {} wooden coffee table with lower shelf and {}", size, wood, leg_desc),
                1 => format!("low {} living room table in {} wood with bottom shelf and {}", size, wood, leg_desc),
                2 => format!("modern {} coffee table featuring {} and lower shelf", wood, leg_desc),
                _ => format!("build a {} {} coffee table with undershelf and {}", size, wood, leg_desc),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} {} trestle dining table with central beam and {}", size, wood, leg_desc),
                1 => format!("heavy {} wooden table with lower trestle stretcher and {}", wood, leg_desc),
                2 => format!("rectangular {} {} trestle table with {}", size, wood, leg_desc),
                _ => format!("create a {} {} wood trestle table with support beam and {}", size, wood, leg_desc),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} wooden dining table with {}", size, wood, leg_desc),
                1 => format!("modern {} rectangular table made of {} wood with {}", size, wood, leg_desc),
                2 => format!("clean {} {} table with beveled edges and {}", size, wood, leg_desc),
                _ => format!("generate a {} {} wood table supported by four {}", size, wood, leg_desc),
            },
        },
        ObjectCategory::Cabinet => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a {} {} enclosed bookcase with {} shelves", size, wood, spec.shelf_count),
                1 => format!("tall {} back-paneled bookcase in {} wood featuring {} shelves", size, wood, spec.shelf_count),
                2 => format!("open-front {} {} cabinet shelving with {} tiers", size, wood, spec.shelf_count),
                _ => format!("build a {} {} wood bookcase cabinet with {} shelves", size, wood, spec.shelf_count),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} {} chest of drawers with three drawers and {} pulls", size, wood, metal),
                1 => format!("modern {} drawer cabinet in {} wood with {} handles", size, wood, metal),
                2 => format!("three-drawer {} {} dresser with {} hardware", size, wood, metal),
                _ => format!("create a {} {} wooden dresser with three stacked drawers and {} pulls", size, wood, metal),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} wooden storage cabinet with two doors and {} handles", size, wood, metal),
                1 => format!("modern {} cabinet in {} wood featuring two doors and {} hardware", size, wood, metal),
                2 => format!("double-door {} {} cabinet with {} vertical handles", size, wood, metal),
                _ => format!("build a {} {} wood cabinet with enclosed doors and {} pulls", size, wood, metal),
            },
        },
        ObjectCategory::Shelf => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a {} {} four-cubby cube organizer shelf", size, wood),
                1 => format!("modern {} grid shelving unit in {} wood", size, wood),
                2 => format!("divided {} {} cube storage shelf", size, wood),
                _ => format!("build a {} {} wood cube organizer shelf", size, wood),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} {} stepped ladder shelf with {} frame", size, wood, metal),
                1 => format!("modern {} leaning display rack with {} uprights", size, metal),
                2 => format!("tiered {} {} open display shelf", size, wood),
                _ => format!("create a {} {} stepped shelf unit with {} posts", size, wood, metal),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} open-frame four-post bookshelf with {} tiers", size, wood, spec.shelf_count),
                1 => format!("minimalist {} open shelving rack in {} wood", size, wood),
                2 => format!("airy {} {} post bookshelf without back panel", size, wood),
                _ => format!("generate a {} {} open wooden shelf stand", size, wood),
            },
        },
        ObjectCategory::Crate => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a {} {} reinforced supply crate with lid and {} handles", size, wood, metal),
                1 => format!("closed {} ammo box in {} wood with {} side grips", size, wood, metal),
                2 => format!("heavy {} {} lidded storage box with {} handles", size, wood, metal),
                _ => format!("build a {} {} lidded wooden cargo box with {} hardware", size, wood, metal),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} {} open harvest crate with wide slats", size, wood),
                1 => format!("rustic {} orchard fruit crate made of {} wood", size, wood),
                2 => format!("ventilated {} {} market crate", size, wood),
                _ => format!("create a {} {} wooden produce crate", size, wood),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} slatted wooden shipping crate", size, wood),
                1 => format!("classic {} cargo crate in {} wood with corner posts", size, wood),
                2 => format!("industrial {} {} slatted transport crate", size, wood),
                _ => format!("generate a {} {} wooden cargo crate", size, wood),
            },
        },
        ObjectCategory::Barrel => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("an open-top hollow {} {} wooden planter barrel with {} hoops", size, wood, metal),
                1 => format!("rustic {} hollow rain barrel in {} wood with {} bands", size, wood, metal),
                2 => format!("lidless {} {} stave barrel with {} rings", size, wood, metal),
                _ => format!("build an open hollow {} {} wooden tub barrel with {} hoops", size, wood, metal),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} {} industrial metal drum barrel with rolling ribs", size, metal),
                1 => format!("heavy {} {} storage drum with reinforced bands", size, metal),
                2 => format!("cylindrical {} {} utility drum barrel", size, metal),
                _ => format!("create a {} {} metal industrial drum", size, metal),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} wooden wine barrel with {} hoops", size, wood, metal),
                1 => format!("classic {} oak-style cask barrel in {} wood with {} bands", size, wood, metal),
                2 => format!("sealed {} {} tavern barrel with {} rings", size, wood, metal),
                _ => format!("generate a {} {} wooden cask barrel with {} hoops", size, wood, metal),
            },
        },
        ObjectCategory::Chest => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a {} {} domed treasure chest with {} lock", size, wood, metal),
                1 => format!("arched-lid {} pirate chest in {} wood with {} clasp", size, wood, metal),
                2 => format!("vaulted {} {} vintage trunk with {} hardware", size, wood, metal),
                _ => format!("build a {} {} arched-lid treasure chest with {} lock", size, wood, metal),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} {} elevated blanket chest on four legs with {} pulls", size, wood, metal),
                1 => format!("legged {} hope chest in {} wood with {} side handles", size, wood, metal),
                2 => format!("raised {} {} wooden chest on corner legs", size, wood),
                _ => format!("create a {} {} four-legged wooden hope chest with {} handles", size, wood, metal),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} flat-lid wooden storage chest with {} clasp", size, wood, metal),
                1 => format!("classic {} storage trunk in {} wood with {} lock", size, wood, metal),
                2 => format!("rectangular {} {} wooden footlocker chest", size, wood),
                _ => format!("generate a {} {} flat-top wooden storage trunk with {} hardware", size, wood, metal),
            },
        },
        ObjectCategory::Lamp => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a tall {} tripod floor lamp with hollow {} fabric shade", wood, fabric),
                1 => format!("modern three-legged {} standing lamp with open {} shade", wood, fabric),
                2 => format!("mid-century {} tripod lamp featuring a hollow {} drum shade", wood, fabric),
                _ => format!("build a tall {} wooden tripod floor lamp with hollow {} shade", wood, fabric),
            },
            2 => match template_idx % 4 {
                0 => format!("a modern {} cantilever desk lamp with {} arm and block base", metal, wood),
                1 => format!("angled {} task reading lamp with hollow {} shade", wood, metal),
                2 => format!("minimalist {} study desk lamp on rectangular block base", metal),
                _ => format!("create a {} and {} architectural desk reading lamp", wood, metal),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} turned {} table lamp with hollow {} shade", size, wood, fabric),
                1 => format!("classic {} bedside lamp in {} wood with open {} shade", size, wood, fabric),
                2 => format!("compact {} accent lamp with hollow {} paper shade", wood, fabric),
                _ => format!("generate a {} {} wooden desk lamp with hollow {} shade", size, wood, fabric),
            },
        },
        ObjectCategory::Lantern => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a {} Japanese garden stone lantern with square block plinth and pagoda roof", size),
                1 => format!("traditional {} toro pedestal lantern with tiered roof", size),
                2 => format!("carved {} garden path lantern with glowing core", size),
                _ => format!("build a {} Japanese pagoda garden lantern", size),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} hexagonal {} table lantern with carry ring", size, metal),
                1 => format!("six-sided {} candle lantern in {} finish", size, metal),
                2 => format!("geometric {} {} glass lantern with peaked roof", size, metal),
                _ => format!("create a {} hexagonal {} glass lantern", size, metal),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} caged storm lantern with protective bars", size, metal),
                1 => format!("vintage {} hurricane lantern in {} metal with top ring", size, metal),
                2 => format!("guarded {} {} camping lantern with glowing glass", size, metal),
                _ => format!("generate a {} {} caged storm lantern", size, metal),
            },
        },
        ObjectCategory::Tool => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a {} double-bit woodcutting axe with {} handle and {} blades", size, wood, metal),
                1 => format!("heavy {} felling axe in {} wood with {} head", size, wood, metal),
                2 => format!("forged {} double-bladed forestry axe with {} shaft", metal, wood),
                _ => format!("build a {} {} double-bit axe with {} handle", size, metal, wood),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} carpenter block plane in {} wood with {} blade", size, wood, metal),
                1 => format!("handcrafted {} smoothing plane with {} iron and front knob", wood, metal),
                2 => format!("woodworking {} hand plane with {} cutting blade", wood, metal),
                _ => format!("create a {} {} woodworking hand plane with {} blade", size, wood, metal),
            },
            _ => match template_idx % 4 {
                0 => format!("a {} {} carpenter joinery mallet with cylindrical handle", size, wood),
                1 => format!("heavy {} woodworking hammer mallet crafted from {} wood", size, wood),
                2 => format!("classic {} {} cabinetmaker mallet", size, wood),
                _ => format!("generate a {} {} wooden carpenter mallet", size, wood),
            },
        },
        ObjectCategory::Prop => match spec.variant_idx {
            1 => match template_idx % 4 {
                0 => format!("a stack of three {} hardcover books", wood),
                1 => format!("three stacked vintage tomes and {} bound books", fabric),
                2 => format!("decorative stack of three antique books"),
                _ => format!("build a stack of three hardcover library books"),
            },
            2 => match template_idx % 4 {
                0 => format!("a {} {} hollow ceremonial goblet chalice cup", size, metal),
                1 => format!("ornate {} open-top trophy cup glass in {} finish", size, metal),
                2 => format!("stemmed {} {} hollow drinking goblet chalice", size, metal),
                _ => format!("create a {} {} hollow ceremonial chalice glass", size, metal),
            },
            _ => {
                let b_word = if spec.base_prim == PartPrimitive::Block { "square block base" } else { "round cylindrical base" };
                let s_word = if spec.body_prim == PartPrimitive::Block { "square block shaft" } else { "cylindrical column shaft" };
                let t_word = if spec.top_prim == PartPrimitive::Block { "square block top" } else { "round cylindrical top" };
                match template_idx % 4 {
                    0 => format!("a {} {} display pedestal with {} and {}", size, wood, b_word, s_word),
                    1 => format!("sculptural {} museum plinth in {} wood with {} and {}", size, wood, s_word, t_word),
                    2 => format!("architectural {} {} pillar featuring {} and {}", size, wood, b_word, t_word),
                    _ => format!("generate a {} {} pedestal column with {}, {}, and {}", size, wood, b_word, s_word, t_word),
                }
            }
        },
    }
}
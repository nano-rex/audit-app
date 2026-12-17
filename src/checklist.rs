//! The Standard audit's checklist: opsaudit's Outlet Inspection Checklist (LS-OPS-INS-01), its
//! criteria, and attaching each criterion to the proper assets of an outlet (area + keyword, then
//! hand-editable). The criteria text is seeded read-only; only the per-outlet asset links change.

use crate::db::Db;
use crate::error::R;
use crate::json::{obj, Value};
use crate::params;

pub const CHECKLIST_VERSION: &str = "LS-OPS-INS-01-R02";

/// (section_key, section_label, subsection_key, subsection_label, item_key, item_label, description).
/// Ported verbatim from opsaudit `lib/checklist-template.ts`.
pub const TEMPLATE: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    ("A", "Front-of-House Inspection", "outlet_entrance", "Outlet Entrance", "signages_branding", "Signages & Branding", "All signs are bright, clean and not faded"),
    ("A", "Front-of-House Inspection", "outlet_entrance", "Outlet Entrance", "posm_entrance", "POSM", "Promotional materials at entrance are relevant and neatly placed"),
    ("A", "Front-of-House Inspection", "outlet_entrance", "Outlet Entrance", "doors", "Doors", "Mechanism opens & closes smoothly; clean handles and fixtures"),
    ("A", "Front-of-House Inspection", "outlet_entrance", "Outlet Entrance", "glass_panels_entrance", "Glass Panels", "No fingerprints, smudges or streaks"),
    ("A", "Front-of-House Inspection", "outlet_entrance", "Outlet Entrance", "entrance_mat", "Entrance Mat", "Clean and properly placed"),
    ("A", "Front-of-House Inspection", "outlet_entrance", "Outlet Entrance", "lobby_waiting_area", "Lobby & Waiting Area", "No debris, stains or wet patches; pleasant scent; music at the right volume; comfortable temperature"),
    ("A", "Front-of-House Inspection", "outlet_entrance", "Outlet Entrance", "furniture_fixtures", "Furniture & Fixtures", "Dust-free and properly arranged"),
    ("A", "Front-of-House Inspection", "outlet_entrance", "Outlet Entrance", "clean_organized_entrance", "Clean & Organized", "Overall are well maintained and not messy"),
    ("A", "Front-of-House Inspection", "reception_counter", "Reception Counter", "counter_surface", "Counter Surface", "Wiped down — no clutter, stains or sticky residue"),
    ("A", "Front-of-House Inspection", "reception_counter", "Reception Counter", "menus", "Menus", "Printed or digital — clean, updated and fully operational"),
    ("A", "Front-of-House Inspection", "reception_counter", "Reception Counter", "pos_system", "POS System", "Ready and functional"),
    ("A", "Front-of-House Inspection", "reception_counter", "Reception Counter", "stationery", "Stationery", "Neatly organised and out of customer sight"),
    ("A", "Front-of-House Inspection", "reception_counter", "Reception Counter", "licenses", "Licenses", "Updated, clean and properly displayed"),
    ("A", "Front-of-House Inspection", "reception_counter", "Reception Counter", "queue_stands", "Queue Stands", "Clean, properly placed and not crooked or leaning"),
    ("A", "Front-of-House Inspection", "reception_counter", "Reception Counter", "staff_presentation", "Staff Presentation", "Presentable and professional look, uniform clean, pressed and worn properly; lanyard and name tag visible; welcoming conduct"),
    ("A", "Front-of-House Inspection", "reception_counter", "Reception Counter", "clean_organized_reception", "Clean & Organized", "Overall are well maintained and not messy"),
    ("A", "Front-of-House Inspection", "free_flow_counter", "Free Flow Counter", "display_presentation", "Display & Presentation", "Counter surface is spotless — no spills or stains"),
    ("A", "Front-of-House Inspection", "free_flow_counter", "Free Flow Counter", "labeling", "Labeling", "All labels clean and correctly placed — no cracks or fading"),
    ("A", "Front-of-House Inspection", "free_flow_counter", "Free Flow Counter", "serving_utensils", "Serving Utensils", "Clean and in correct positions"),
    ("A", "Front-of-House Inspection", "free_flow_counter", "Free Flow Counter", "stock_level_ff", "Stock Level", "Adequate — nothing empty or below serving requirement"),
    ("A", "Front-of-House Inspection", "free_flow_counter", "Free Flow Counter", "condiments", "Condiments", "Creamer, sugar and stirrers fully stocked and clean"),
    ("A", "Front-of-House Inspection", "free_flow_counter", "Free Flow Counter", "clean_organized_free_flow", "Clean & Organized", "Overall are well maintained and not messy"),
    ("A", "Front-of-House Inspection", "corridors_walkways", "Corridors & Walkways", "floors_corridors", "Floors", "Clean and dry — no peeling or torn stickers"),
    ("A", "Front-of-House Inspection", "corridors_walkways", "Corridors & Walkways", "walls_skirting", "Walls & Skirting", "Free of marks, scuffs or stains"),
    ("A", "Front-of-House Inspection", "corridors_walkways", "Corridors & Walkways", "no_obstruction", "No Obstruction", "Walkways and fire exits kept clear"),
    ("A", "Front-of-House Inspection", "corridors_walkways", "Corridors & Walkways", "wall_artwork", "Wall Artwork", "Clean, properly hung and functional (digital or lightbox)"),
    ("A", "Front-of-House Inspection", "corridors_walkways", "Corridors & Walkways", "lighting_corridors", "Lighting", "Fully functional and at correct brightness (warm white)"),
    ("A", "Front-of-House Inspection", "corridors_walkways", "Corridors & Walkways", "posm_display", "POSM Display", "Updated, clean, organised and fully functional"),
    ("A", "Front-of-House Inspection", "corridors_walkways", "Corridors & Walkways", "clean_organized_corridors", "Clean & Organized", "Overall are well maintained and not messy"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "floors_toilets", "Floors", "Swept, mopped and dry — no standing water or stains"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "mirrors", "Mirrors", "Streak-free and polished"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "sinks", "Sinks", "Scrubbed clean, taps polished"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "toilet_bowls_urinals", "Toilet Bowls / Urinals", "Scrubbed clean and odor-free, with urinal mat"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "cubicle_doors", "All Cubicle Doors", "Hinges working, locks functional"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "walls_partitions", "Walls & Partitions", "Clean and free of graffiti or marks"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "consumable_supplies", "Consumable Supplies", "Soap dispensers filled and working; toilet paper in adequate supply"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "dustbins", "Dustbins", "Emptied and properly placed (including sanitary bins)"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "ambient_toilets", "Ambient", "Air fresheners working and pleasant"),
    ("A", "Front-of-House Inspection", "toilets", "Toilets — General Cleanliness", "maintenance_check", "Maintenance Check", "All lights working; exhaust fan functional; no leaking taps/pipes or faulty flush, no loose parts/equipments"),
    ("A", "Front-of-House Inspection", "smoking_room", "Smoking Room", "floors_smoking", "Floors", "Swept and mopped — no ash or cigarette debris"),
    ("A", "Front-of-House Inspection", "smoking_room", "Smoking Room", "glass_panels_smoking", "Glass Panels", "Clean inside and out"),
    ("A", "Front-of-House Inspection", "smoking_room", "Smoking Room", "ashtrays_bins", "Ashtrays & Bins", "Emptied and cleaned"),
    ("A", "Front-of-House Inspection", "smoking_room", "Smoking Room", "odor_ventilation", "Odor & Ventilation", "Exhaust fan working and odor controlled"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "floors_kroom", "Floors", "Swept and mopped"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "walls_kroom", "Walls", "Clean and free of stains or peeling"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "furniture_kroom", "Furniture", "Dusted, wiped and properly arranged"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "cushions_upholstery", "Cushions / Upholstery", "Free of tears, stains or odor"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "room_ambiance", "Room Ambiance", "Smells fresh — no stale smoke or odor"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "doors_kroom", "Doors", "Handle works and hinges secure"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "amenities_setup", "Amenities Setup", "Tissue stocked; table flip menu correctly positioned"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "room_signage", "Room Signage", "Clean and in working order — not crooked"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "maintenance_check_kroom", "Maintenance Check", "All lights working; no loose switches/parts/equipments"),
    ("A", "Front-of-House Inspection", "k_room", "K-Room", "clean_organized_kroom", "Clean & Organized", "Overall are well maintained and not messy"),
    ("A", "Front-of-House Inspection", "audio_visual", "Audio Visual Systems", "tv_touchscreen", "TV & Touchscreen", "Clean and functional — no dimming or lag"),
    ("A", "Front-of-House Inspection", "audio_visual", "Audio Visual Systems", "microphones", "Microphones", "Wiped and sanitised; battery fully charged and tested"),
    ("A", "Front-of-House Inspection", "audio_visual", "Audio Visual Systems", "sound_system", "Sound System", "Working condition — volume, bass and treble balanced"),
    ("A", "Front-of-House Inspection", "audio_visual", "Audio Visual Systems", "remote_controls", "Remote Controls", "Batteries checked — all buttons responsive"),
    ("A", "Front-of-House Inspection", "audio_visual", "Audio Visual Systems", "lightings_av", "Lightings", "All modes functional"),
    ("A", "Front-of-House Inspection", "audio_visual", "Audio Visual Systems", "kod_system", "KOD System", "Software updated; song catalogue accessible"),
    ("A", "Front-of-House Inspection", "audio_visual", "Audio Visual Systems", "room_service_panel", "Room Service Panel", "Working condition and tested"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "equipment_bk", "Equipment", "Clean, degreased and in running condition"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "table_top_counter", "Table Top & Counter", "Clean and organised"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "utensils_bk", "Utensils", "Stored correctly, organised and clean"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "floor_bk", "Floor", "Swept, mopped and dry — no standing water or stains"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "sink_piping", "Sink & Piping", "Clean with no leaks detected"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "drainage", "Drainage", "Cleared and odor-free"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "exhaust_hood", "Exhaust Hood", "Filter cleaned — no grease build-up"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "sop_bk", "SOP", "Updated and properly displayed"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "cleaning_tools", "Cleaning Tools", "Mops, brooms and tools clean and properly placed"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "safety_bk", "Safety", "Fire extinguisher available and not expired"),
    ("B", "Back-of-House Inspection", "bar_kitchen", "Bar & Kitchen", "clean_organized_bar_kitchen", "Clean & Organized", "Overall are well maintained and not messy"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "fifo", "FIFO", "Applied and checked"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "chiller_freezer", "Chiller & Freezer", "Clean; temperature within range; no ice build-up"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "organisation_storage", "Organisation", "Stock labelled with received date; no expired or damaged product"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "par_level", "Par Level", "No critically low stock items"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "open_items", "Open Items", "Bottles and packaging sealed and stored correctly"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "floor_storage", "Floor", "Swept, mopped and dry — no standing water or stains"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "chemicals", "Chemicals", "Stored separately and clearly labelled"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "disposal_waste", "Disposal & Waste", "Accumulated rubbish and broken items cleared for proper disposal"),
    ("B", "Back-of-House Inspection", "storage_area", "Storage Area", "clean_organized_storage", "Clean & Organized", "Overall are well maintained and not messy"),
    ("B", "Back-of-House Inspection", "server_room", "Server Room", "floor_server", "Floor", "Swept and mopped"),
    ("B", "Back-of-House Inspection", "server_room", "Server Room", "equipment_server", "Equipment", "All equipment fully functional, organised and clutter-free"),
    ("B", "Back-of-House Inspection", "server_room", "Server Room", "cable_wiring_server", "Cable & Wiring", "Cables labelled and neat — no exposed wiring"),
    ("B", "Back-of-House Inspection", "server_room", "Server Room", "room_temperature", "Room Temperature", "Within safe operating range"),
    ("B", "Back-of-House Inspection", "server_room", "Server Room", "security_safety_server", "Security & Safety", "Locked with restricted access; fire extinguisher available and not expired"),
    ("B", "Back-of-House Inspection", "server_room", "Server Room", "organized_server", "Clean & Organized", "Overall are well maintained and not messy"),
    ("B", "Back-of-House Inspection", "super_room", "Super Room", "floor_super", "Floor", "Swept and mopped"),
    ("B", "Back-of-House Inspection", "super_room", "Super Room", "equipment_super", "Equipment", "All equipment fully functional, organised and clutter-free"),
    ("B", "Back-of-House Inspection", "super_room", "Super Room", "cable_wiring_super", "Cable & Wiring", "Cables labelled and neat — no exposed wiring"),
    ("B", "Back-of-House Inspection", "super_room", "Super Room", "security_safety_super", "Security & Safety", "Locked with restricted access; fire extinguisher available and not expired"),
    ("B", "Back-of-House Inspection", "super_room", "Super Room", "organized_super", "Clean & Organized", "Overall are well maintained and not messy"),
];

/// Keywords that match an outlet zone/location name to a checklist subsection (the "area").
fn area_keywords(subsection_key: &str) -> &'static [&'static str] {
    match subsection_key {
        "outlet_entrance" => &["entrance", "lobby", "front"],
        "reception_counter" => &["reception", "counter", "front desk"],
        "free_flow_counter" => &["free flow", "freeflow", "free-flow", "pantry", "counter"],
        "corridors_walkways" => &["corridor", "walkway", "hallway", "passage"],
        "toilets" => &["toilet", "washroom", "restroom", "lavatory"],
        "smoking_room" => &["smoking", "smoke"],
        // Only the karaoke rooms: a bare "room" would take the Server, Super and Smoking Rooms too.
        "k_room" => &["k-room", "k room", "kroom", "karaoke room", "karaoke"],
        "audio_visual" => &["audio", "visual", "a/v", "av", "sound"],
        "bar_kitchen" => &["bar", "kitchen", "pantry"],
        "storage_area" => &["storage", "store", "stock", "warehouse"],
        "server_room" => &["server"],
        "super_room" => &["super"],
        _ => &[],
    }
}

/// Equipment-specific criteria and the asset name/type keywords that mark the proper assets. A
/// criterion not listed here is area-wide: it attaches every asset in its matched area.
fn equipment_keywords(item_key: &str) -> Option<&'static [&'static str]> {
    Some(match item_key {
        "pos_system" => &["pos"],
        "menus" => &["menu"],
        "queue_stands" => &["queue", "stanchion", "q-stand", "q stand"],
        "microphones" => &["mic", "microphone"],
        "tv_touchscreen" => &["tv", "television", "touchscreen", "touch screen", "screen", "monitor", "display"],
        "sound_system" => &["speaker", "amplifier", "amp", "mixer", "sound", "audio"],
        "remote_controls" => &["remote"],
        "lightings_av" => &["light", "lamp", "led", "par can", "spotlight"],
        "lighting_corridors" => &["light", "lamp", "led", "downlight"],
        "room_service_panel" => &["panel", "service station", "call system"],
        "exhaust_hood" => &["exhaust", "hood", "extractor"],
        "chiller_freezer" => &["chiller", "freezer", "fridge", "refriger", "cold room"],
        "sink_piping" => &["sink", "pipe", "piping", "tap", "faucet"],
        "cable_wiring_server" | "cable_wiring_super" => &["cable", "wiring", "switch", "router", "network", "patch"],
        "doors" | "doors_kroom" => &["door"],
        "glass_panels_entrance" | "glass_panels_smoking" => &["glass", "window", "panel", "door"],
        _ => return None,
    })
}

struct Asset {
    id: i64,
    name: String,
    atype: String,
    zone: String,
    location: String,
}

fn loose_contains(a: &str, b: &str) -> bool {
    b.len() >= 2 && (a.contains(b) || (a.len() >= 2 && b.contains(a)))
}

impl Asset {
    fn in_area(&self, keywords: &[&str]) -> bool {
        let zone = self.zone.to_lowercase();
        let location = self.location.to_lowercase();
        keywords.iter().any(|kw| loose_contains(&zone, kw) || loose_contains(&location, kw))
    }
    /// A karaoke room's asset: in an R-*/M-* location, the K Rooms zone, or a "K-Room" place.
    fn in_k_room(&self) -> bool {
        crate::locations::is_k_room(&self.location) || self.in_area(area_keywords("k_room"))
    }
    /// Whether the asset stands in a subsection's area. A karaoke room's assets belong to the
    /// K-Room checks only, so a room's door or speaker never joins the entrance or the AV checks.
    fn belongs_to(&self, subsection_key: &str) -> bool {
        if subsection_key == "k_room" {
            return self.in_k_room();
        }
        !self.in_k_room() && self.in_area(area_keywords(subsection_key))
    }
    /// Whether the asset's location is one of the checklist's areas at all.
    fn has_area(&self) -> bool {
        self.in_k_room() || TEMPLATE.iter().any(|row| row.2 != "k_room" && self.in_area(area_keywords(row.2)))
    }
    /// A KOD player: an asset named (or typed) "KOD PLAYER…", in any case or spacing.
    fn is_kod_player(&self) -> bool {
        let starts = |text: &str| {
            let squashed: String = text.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
            squashed.starts_with("kodplayer")
        };
        starts(&self.name) || starts(&self.atype)
    }
    fn matches_keyword(&self, keywords: &[&str]) -> bool {
        let name = self.name.to_lowercase();
        let atype = self.atype.to_lowercase();
        keywords.iter().any(|kw| name.contains(kw) || atype.contains(kw))
    }
}

fn load_assets(db: &Db, outlet: &str) -> R<Vec<Asset>> {
    let rows = db.rows(
        "SELECT id, COALESCE(NULLIF(name, ''), asset_id) AS name, COALESCE(NULLIF(type, ''), equipment_type) AS atype, \
         COALESCE(zone, '') AS zone, COALESCE(location, '') AS location FROM equipment WHERE outlet = ? ORDER BY id",
        params![outlet],
    )?;
    Ok(rows.iter().map(|row| Asset {
        id: row.int("id"),
        name: row.str("name"),
        atype: row.str("atype"),
        zone: row.str("zone"),
        location: row.str("location"),
    }).collect())
}

/// The asset ids that auto-attach to one criterion of an outlet, by area then keyword.
/// - An area-wide criterion (floors, cleanliness, …) takes every asset in its area.
/// - An equipment criterion takes the assets in its area that match its keywords. When its area
///   has none, it may take matching assets placed in no checklist area, but never another area's:
///   the entrance's Doors do not take the karaoke rooms' doors.
fn auto_links_for(item_key: &str, subsection_key: &str, assets: &[Asset]) -> Vec<i64> {
    // The KOD System check covers the outlet's KOD players, wherever they stand (the rooms too).
    if item_key == "kod_system" {
        return assets.iter().filter(|asset| asset.is_kod_player()).map(|asset| asset.id).collect();
    }
    let in_area: Vec<&Asset> = assets.iter().filter(|asset| asset.belongs_to(subsection_key)).collect();
    match equipment_keywords(item_key) {
        Some(keywords) => {
            let matched: Vec<i64> = in_area.iter().filter(|asset| asset.matches_keyword(keywords)).map(|asset| asset.id).collect();
            if !matched.is_empty() {
                return matched;
            }
            assets.iter()
                .filter(|asset| !asset.has_area() && asset.matches_keyword(keywords))
                .map(|asset| asset.id)
                .collect()
        }
        None => in_area.iter().map(|asset| asset.id).collect(),
    }
}

/// Rebuild every criterion's asset links for an outlet from the current asset register.
pub fn auto_attach(db: &Db, outlet: &str) -> R<()> {
    let assets = load_assets(db, outlet)?;
    let now = crate::clock::now_ms();
    db.exec("DELETE FROM checklist_asset_links WHERE outlet_code = ?", params![outlet])?;
    for row in TEMPLATE {
        let (_, _, subsection_key, _, item_key, _, _) = *row;
        for id in auto_links_for(item_key, subsection_key, &assets) {
            db.exec(
                "INSERT OR IGNORE INTO checklist_asset_links (outlet_code, item_key, equipment_id, created_at) VALUES (?, ?, ?, ?)",
                params![outlet, item_key, id, now],
            )?;
        }
    }
    Ok(())
}

/// Rebuild the links of every outlet that was never edited by hand, after a change to how assets
/// are matched. An automatic build writes all of an outlet's links at one time; a hand edit writes
/// its own later time, so an outlet whose links carry more than one time is left as edited.
pub fn rebuild_unedited_links(db: &Db) -> R<usize> {
    let outlets = db.rows(
        "SELECT outlet_code FROM checklist_asset_links GROUP BY outlet_code HAVING COUNT(DISTINCT created_at) = 1",
        params![],
    )?;
    for row in &outlets {
        auto_attach(db, &row.str("outlet_code"))?;
    }
    Ok(outlets.len())
}

/// Re-link one criterion of every outlet from the current asset register, after a change to how
/// that criterion's assets are matched. Other criteria, edited by hand or not, are left alone.
pub fn rebuild_item_links(db: &Db, item_key: &str) -> R<()> {
    let row = TEMPLATE.iter().find(|row| row.4 == item_key).ok_or_else(|| crate::error::bad("Unknown checklist item"))?;
    let outlets = db.rows("SELECT DISTINCT outlet_code FROM checklist_asset_links", params![])?;
    let now = crate::clock::now_ms();
    for outlet in outlets.iter().map(|row| row.str("outlet_code")) {
        let assets = load_assets(db, &outlet)?;
        db.exec("DELETE FROM checklist_asset_links WHERE outlet_code = ? AND item_key = ?", params![outlet, item_key])?;
        for id in auto_links_for(item_key, row.2, &assets) {
            db.exec(
                "INSERT OR IGNORE INTO checklist_asset_links (outlet_code, item_key, equipment_id, created_at) VALUES (?, ?, ?, ?)",
                params![outlet, item_key, id, now],
            )?;
        }
    }
    Ok(())
}

/// Replace the asset links of one criterion (a hand edit).
pub fn set_links(db: &Db, outlet: &str, item_key: &str, equipment_ids: &[i64]) -> R<()> {
    if !TEMPLATE.iter().any(|row| row.4 == item_key) {
        return Err(crate::error::bad("Unknown checklist item"));
    }
    let now = crate::clock::now_ms();
    db.exec("DELETE FROM checklist_asset_links WHERE outlet_code = ? AND item_key = ?", params![outlet, item_key])?;
    for id in equipment_ids {
        if db.exists("SELECT 1 FROM equipment WHERE id = ? AND outlet = ?", params![id, outlet])? {
            db.exec(
                "INSERT OR IGNORE INTO checklist_asset_links (outlet_code, item_key, equipment_id, created_at) VALUES (?, ?, ?, ?)",
                params![outlet, item_key, id, now],
            )?;
        }
    }
    Ok(())
}

/// The full Standard checklist for an outlet: criteria grouped by section/subsection, each with its
/// attached assets. Auto-attaches on first use so a new outlet is never empty.
pub fn checklist_for_outlet(db: &Db, outlet: &str) -> R<Value> {
    if !db.exists("SELECT 1 FROM checklist_asset_links WHERE outlet_code = ?", params![outlet])? {
        auto_attach(db, outlet)?;
    }
    let assets = load_assets(db, outlet)?;
    let link_rows = db.rows("SELECT item_key, equipment_id FROM checklist_asset_links WHERE outlet_code = ?", params![outlet])?;
    let asset_value = |asset: &Asset| obj([
        ("id", Value::Int(asset.id)),
        ("name", Value::str(&asset.name)),
        ("type", Value::str(&asset.atype)),
        ("zone", Value::str(&asset.zone)),
        ("location", Value::str(&asset.location)),
    ]);

    // Accumulate in template order (sections and subsections are contiguous in TEMPLATE), then
    // convert to a Value, since Value is build-then-assemble with no mutable traversal.
    struct SubAcc { key: &'static str, label: &'static str, items: Vec<Value> }
    struct SecAcc { key: &'static str, label: &'static str, subs: Vec<SubAcc> }
    let mut secs: Vec<SecAcc> = Vec::new();
    for row in TEMPLATE {
        let (section_key, section_label, subsection_key, subsection_label, item_key, item_label, description) = *row;
        let attached: Vec<Value> = link_rows.iter()
            .filter(|link| link.str("item_key") == item_key)
            .filter_map(|link| assets.iter().find(|asset| asset.id == link.int("equipment_id")))
            .map(asset_value)
            .collect();
        let item = obj([
            ("key", Value::str(item_key)),
            ("label", Value::str(item_label)),
            ("description", Value::str(description)),
            ("assets", Value::Array(attached)),
        ]);
        if secs.last().map(|s| s.key) != Some(section_key) {
            secs.push(SecAcc { key: section_key, label: section_label, subs: Vec::new() });
        }
        let sec = secs.last_mut().unwrap();
        if sec.subs.last().map(|s| s.key) != Some(subsection_key) {
            sec.subs.push(SubAcc { key: subsection_key, label: subsection_label, items: Vec::new() });
        }
        sec.subs.last_mut().unwrap().items.push(item);
    }
    let sections: Vec<Value> = secs.into_iter().map(|sec| obj([
        ("key", Value::str(sec.key)),
        ("label", Value::str(sec.label)),
        ("subsections", Value::Array(sec.subs.into_iter().map(|sub| obj([
            ("key", Value::str(sub.key)),
            ("label", Value::str(sub.label)),
            ("items", Value::Array(sub.items)),
        ])).collect())),
    ])).collect();
    Ok(obj([
        ("version", Value::str(CHECKLIST_VERSION)),
        ("outlet", Value::str(outlet)),
        ("sections", Value::Array(sections)),
    ]))
}

/// Seed the criteria table from the template (idempotent). Called from migrate().
pub fn seed_criteria(db: &Db) -> R<()> {
    let now = crate::clock::now_ms();
    for (sequence, row) in TEMPLATE.iter().enumerate() {
        let (section_key, section_label, subsection_key, subsection_label, item_key, item_label, description) = *row;
        db.exec(
            "INSERT OR IGNORE INTO checklist_criteria \
             (section_key, section_label, subsection_key, subsection_label, item_key, item_label, description, sequence, active, created_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1, ?)",
            params![section_key, section_label, subsection_key, subsection_label, item_key, item_label, description, sequence as i64, now],
        )?;
    }
    Ok(())
}

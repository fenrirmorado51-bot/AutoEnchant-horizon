use horizon_mod_sdk::{
    Mod, Registration, command,
    game,
    storage,
    ui::{self, ButtonWidget, Widget},
};

#[derive(Clone, Copy)]
struct EnchantDef {
    id: &'static str,
    label: &'static str,
    max: u8,
    group: u8,
}
struct CategoryDef {
    name: &'static str,
    tag: &'static str,
    slots: &'static [&'static str],
    enchants: &'static [EnchantDef],
}
const fn e(id: &'static str, label: &'static str, max: u8, group: u8) -> EnchantDef {
    EnchantDef { id, label, max, group }
}
const HANDS: &[&str] = &["weapon.mainhand", "weapon.offhand"];
const SWORD: &[EnchantDef] = &[
    e("sharpness","Sharpness",5,1), e("smite","Smite",5,1),
    e("bane_of_arthropods","Bane of Arthropods",5,1), e("knockback","Knockback",2,0),
    e("fire_aspect","Fire Aspect",2,0), e("looting","Looting",3,0),
    e("sweeping_edge","Sweeping Edge",3,0), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,0), e("vanishing_curse","Curse of Vanishing",1,0),
];
const PICKAXE: &[EnchantDef] = &[
    e("efficiency","Efficiency",5,0), e("silk_touch","Silk Touch",1,8),
    e("fortune","Fortune",3,8), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,0), e("vanishing_curse","Curse of Vanishing",1,0),
];
const AXE: &[EnchantDef] = &[
    e("efficiency","Efficiency",5,0), e("silk_touch","Silk Touch",1,2),
    e("fortune","Fortune",3,2), e("sharpness","Sharpness",5,1),
    e("smite","Smite",5,1), e("bane_of_arthropods","Bane of Arthropods",5,1),
    e("unbreaking","Unbreaking",3,0), e("mending","Mending",1,0),
    e("vanishing_curse","Curse of Vanishing",1,0),
];
const SHOVEL: &[EnchantDef] = &[
    e("efficiency","Efficiency",5,0), e("silk_touch","Silk Touch",1,2),
    e("fortune","Fortune",3,2), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,0), e("vanishing_curse","Curse of Vanishing",1,0),
];
const HOE: &[EnchantDef] = &[
    e("efficiency","Efficiency",5,0), e("silk_touch","Silk Touch",1,2),
    e("fortune","Fortune",3,2), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,0), e("vanishing_curse","Curse of Vanishing",1,0),
];
const HELMET: &[EnchantDef] = &[
    e("protection","Protection",4,2), e("fire_protection","Fire Protection",4,2),
    e("blast_protection","Blast Protection",4,2), e("projectile_protection","Projectile Protection",4,2),
    e("respiration","Respiration",3,0), e("aqua_affinity","Aqua Affinity",1,0),
    e("thorns","Thorns",3,0), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,0), e("vanishing_curse","Curse of Vanishing",1,0),
];
const CHEST: &[EnchantDef] = &[
    e("protection","Protection",4,2), e("fire_protection","Fire Protection",4,2),
    e("blast_protection","Blast Protection",4,2), e("projectile_protection","Projectile Protection",4,2),
    e("thorns","Thorns",3,0), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,0), e("vanishing_curse","Curse of Vanishing",1,0),
];
const LEGS: &[EnchantDef] = &[
    e("protection","Protection",4,2), e("fire_protection","Fire Protection",4,2),
    e("blast_protection","Blast Protection",4,2), e("projectile_protection","Projectile Protection",4,2),
    e("swift_sneak","Swift Sneak",3,0), e("thorns","Thorns",3,0),
    e("unbreaking","Unbreaking",3,0), e("mending","Mending",1,0),
    e("vanishing_curse","Curse of Vanishing",1,0),
];
const BOOTS: &[EnchantDef] = &[
    e("protection","Protection",4,2), e("fire_protection","Fire Protection",4,2),
    e("blast_protection","Blast Protection",4,2), e("projectile_protection","Projectile Protection",4,2),
    e("feather_falling","Feather Falling",4,0), e("depth_strider","Depth Strider",3,3),
    e("frost_walker","Frost Walker",2,3), e("soul_speed","Soul Speed",3,0),
    e("thorns","Thorns",3,0), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,0), e("vanishing_curse","Curse of Vanishing",1,0),
];
const BOW: &[EnchantDef] = &[
    e("power","Power",5,0), e("punch","Punch",2,0), e("flame","Flame",1,0),
    e("infinity","Infinity",1,4), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,4), e("vanishing_curse","Curse of Vanishing",1,0),
];
const CROSSBOW: &[EnchantDef] = &[
    e("quick_charge","Quick Charge",3,0), e("multishot","Multishot",1,5),
    e("piercing","Piercing",4,5), e("unbreaking","Unbreaking",3,0),
    e("mending","Mending",1,0), e("vanishing_curse","Curse of Vanishing",1,0),
];
const TRIDENT: &[EnchantDef] = &[
    e("loyalty","Loyalty",3,6), e("impaling","Impaling",5,0),
    e("riptide","Riptide",3,6), e("channeling","Channeling",1,0),
    e("unbreaking","Unbreaking",3,0), e("mending","Mending",1,0),
    e("vanishing_curse","Curse of Vanishing",1,0),
];
const MACE: &[EnchantDef] = &[
    e("density","Density",5,7), e("breach","Breach",4,7),
    e("wind_burst","Wind Burst",3,0), e("smite","Smite",5,7),
    e("bane_of_arthropods","Bane of Arthropods",5,7),
    e("unbreaking","Unbreaking",3,0), e("mending","Mending",1,0),
    e("vanishing_curse","Curse of Vanishing",1,0),
];
const ROD: &[EnchantDef] = &[
    e("luck_of_the_sea","Luck of the Sea",3,0), e("lure","Lure",3,0),
    e("unbreaking","Unbreaking",3,0), e("mending","Mending",1,0),
    e("vanishing_curse","Curse of Vanishing",1,0),
];
const CATEGORIES: &[CategoryDef] = &[
    CategoryDef { name:"Sword", tag:"#minecraft:swords", slots:HANDS, enchants:SWORD },
    CategoryDef { name:"Pickaxe", tag:"#minecraft:pickaxes", slots:HANDS, enchants:PICKAXE },
    CategoryDef { name:"Axe", tag:"#minecraft:axes", slots:HANDS, enchants:AXE },
    CategoryDef { name:"Shovel", tag:"#minecraft:shovels", slots:HANDS, enchants:SHOVEL },
    CategoryDef { name:"Hoe", tag:"#minecraft:hoes", slots:HANDS, enchants:HOE },
    CategoryDef { name:"Helmet", tag:"#minecraft:enchantable/head_armor", slots:&["armor.head"], enchants:HELMET },
    CategoryDef { name:"Chest armor", tag:"#minecraft:enchantable/chest_armor", slots:&["armor.chest"], enchants:CHEST },
    CategoryDef { name:"Leggings", tag:"#minecraft:enchantable/leg_armor", slots:&["armor.legs"], enchants:LEGS },
    CategoryDef { name:"Boots", tag:"#minecraft:enchantable/foot_armor", slots:&["armor.feet"], enchants:BOOTS },
    CategoryDef { name:"Bow", tag:"#minecraft:enchantable/bow", slots:HANDS, enchants:BOW },
    CategoryDef { name:"Crossbow", tag:"#minecraft:enchantable/crossbow", slots:HANDS, enchants:CROSSBOW },
    CategoryDef { name:"Trident", tag:"#minecraft:enchantable/trident", slots:HANDS, enchants:TRIDENT },
    CategoryDef { name:"Mace", tag:"#minecraft:enchantable/mace", slots:HANDS, enchants:MACE },
    CategoryDef { name:"Fishing rod", tag:"#minecraft:enchantable/fishing", slots:HANDS, enchants:ROD },
];

const PREVIOUS: u32 = 1;
const NEXT: u32 = 2;
const FIRST_ENCHANT: u32 = 1000;

struct AutoEnchant {
    category: usize,
    levels: Vec<Vec<u8>>,
    ui_ready: bool,
    ui_refresh: u8,
}
impl AutoEnchant {
    fn defaults() -> Vec<Vec<u8>> {
        CATEGORIES.iter().map(|c| vec![0; c.enchants.len()]).collect()
    }
    fn load() -> Self {
        let mut state = Self { category: 0, levels: Self::defaults(), ui_ready: false, ui_refresh: 0 };
        if let Some(bytes) = storage::get("category") {
            if let Ok(s) = String::from_utf8(bytes) {
                state.category = s.trim().parse::<usize>().unwrap_or(0).min(CATEGORIES.len()-1);
            }
        }
        if let Some(bytes) = storage::get("levels") {
            if let Ok(s) = String::from_utf8(bytes) {
                for line in s.lines() {
                    let mut parts = line.split(',');
                    let (Some(a),Some(b),Some(v)) = (parts.next(),parts.next(),parts.next()) else { continue };
                    let (Ok(a),Ok(b),Ok(v)) = (a.parse::<usize>(),b.parse::<usize>(),v.parse::<u8>()) else { continue };
                    if let Some(level) = state.levels.get_mut(a).and_then(|row| row.get_mut(b)) {
                        *level = v.min(CATEGORIES[a].enchants[b].max);
                    }
                }
            }
        }
        state
    }
    fn save(&self) {
        let mut data = String::new();
        for (cat, row) in self.levels.iter().enumerate() {
            for (idx, level) in row.iter().enumerate() {
                data.push_str(&format!("{cat},{idx},{level}\n"));
            }
        }
        let _ = storage::set("levels", data.as_bytes());
        let _ = storage::set("category", self.category.to_string().as_bytes());
    }
    fn page(&self) {
        let c = &CATEGORIES[self.category];
        // Keep the settings page to the same simple button widgets used by
        // Horizon's official Zoom mod; category information is a button too.
        let mut widgets = vec![
            Widget::Button(ButtonWidget {
                id: 10,
                label: format!("Category {}/{}: {}", self.category + 1, CATEGORIES.len(), c.name),
            }),
            Widget::Button(ButtonWidget { id: PREVIOUS, label: "Previous category".into() }),
            Widget::Button(ButtonWidget { id: NEXT, label: "Next category".into() }),
        ];
        for (i, def) in c.enchants.iter().enumerate() {
            let level = self.levels[self.category][i];
            let value = if level == 0 { "OFF".to_string() } else { format!("Level {level}") };
            widgets.push(Widget::Button(ButtonWidget {
                id: FIRST_ENCHANT + i as u32,
                label: format!("{}: {} (max {})", def.label, value, def.max),
            }));
        }
        ui::set_settings(&widgets);
    }
    fn commands(&self) -> Vec<String> {
        let mut commands = Vec::new();
        for (cat_index, category) in CATEGORIES.iter().enumerate() {
            let active: Vec<String> = category.enchants.iter().enumerate()
                .filter_map(|(i, def)| {
                    let level = self.levels[cat_index][i];
                    (level > 0).then(|| format!("\"minecraft:{}\":{}", def.id, level))
                }).collect();
            if active.is_empty() { continue; }
            let entries = active.join(",");
            for slot in category.slots {
                commands.push(format!(
                    "execute if items entity @s {slot} {} run item modify entity @s {slot} {{type:\"minecraft:set_enchantments\",enchantments:{{{entries}}},add:false}}",
                    category.tag
                ));
            }
        }
        commands
    }
}
impl Mod for AutoEnchant {
    fn init() -> Result<(Self, Registration), String> {
        let state = Self::load();
        state.page();
        Ok((state, Registration::new().on_tick().on_frame()))
    }
    fn frame(&mut self, _seconds: f32) {\n        // Re-publish the settings page after startup, then periodically. This\n        // also recovers if the host missed the init-time UI update.\n        if self.ui_refresh == 0 {\n            self.page();\n            self.ui_refresh = 30;\n        } else {\n            self.ui_refresh -= 1;\n        }\n    }\n    fn tick(&mut self, tick: u64) {
        if !self.ui_ready {\n            self.page();\n            self.ui_ready = true;\n        }\n        if tick % 10 != 0 || game::get_player().is_none() { return; }
        let commands = self.commands();
        if !commands.is_empty() {
            command::run_quiet(&commands);
        }
    }
    fn ui_select(&mut self, id: u32, _row: u32) {
        match id {
            PREVIOUS => self.category = (self.category + CATEGORIES.len() - 1) % CATEGORIES.len(),
            NEXT => self.category = (self.category + 1) % CATEGORIES.len(),
            _ if id >= FIRST_ENCHANT => {
                let i = (id - FIRST_ENCHANT) as usize;
                if let Some(def) = CATEGORIES[self.category].enchants.get(i).copied() {
                    let old = self.levels[self.category][i];
                    let next = if old >= def.max { 0 } else { old + 1 };
                    self.levels[self.category][i] = next;
                    if next > 0 && def.group != 0 {
                        for (other, candidate) in CATEGORIES[self.category].enchants.iter().enumerate() {
                            if other != i && candidate.group == def.group {
                                self.levels[self.category][other] = 0;
                            }
                        }
                    }
                }
            }
            _ => return,
        }
        self.save();
        self.page();
    }
    fn ui_settings_opened(&mut self) {
        self.page();
    }
}
horizon_mod_sdk::export_mod!(AutoEnchant);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn categories_have_valid_slot_targets_and_nonempty_enchantments() {
        assert!(CATEGORIES.iter().all(|c| !c.slots.is_empty() && !c.enchants.is_empty()));
        assert!(CATEGORIES.iter().all(|c| c.enchants.iter().all(|e| e.max > 0)));
    }
    #[test]
    fn exclusive_sets_are_declared() {
        for c in CATEGORIES {
            let ids: Vec<_> = c.enchants.iter().filter(|e| e.group == 1).map(|e| e.id).collect();
            assert!(ids.len() < 2 || ids.iter().all(|id| *id != "sharpness" || ids.contains(&"smite")));
        }
    }
}

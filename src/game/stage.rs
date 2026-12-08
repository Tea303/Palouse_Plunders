use super::enemy::EnemyKind;
use super::environment::{Scenery, SceneryKind};
use macroquad::prelude::{Rect, Vec2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Fields,
    Campus,
    Downtown,
}
impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fields => "Palouse Fields",
            Self::Campus => "WSU Campus",
            Self::Downtown => "Downtown Pullman",
        }
    }
    pub fn landmarks(self) -> &'static [Landmark] {
        match self {
            Self::Fields => FIELDS,
            Self::Campus => CAMPUS,
            Self::Downtown => DOWNTOWN,
        }
    }
    pub fn pavement(self) -> &'static [Rect] {
        match self {
            Self::Fields => &[],
            Self::Campus => CAMPUS_PAVEMENT,
            Self::Downtown => DOWNTOWN_PAVEMENT,
        }
    }
    pub fn regular(self, wave: u32, n: usize) -> EnemyKind {
        use EnemyKind::*;
        let roster: &[EnemyKind] = match self {
            Self::Fields => &[
                Squirrel, Coyote, Raven, Tumbleweed, Scarecrow, WildBoar, Moose, Bear,
            ],
            Self::Campus => &[
                Squirrel,
                Husky,
                ScooterRider,
                WsuPolice,
                RivalMascot,
                FratGuy,
            ],
            Self::Downtown => &[StreetPigeon, Police, BeerCan, RunawayCart, ScooterRider],
        };
        let unlocked = (wave.max(1) as usize).min(roster.len());
        roster[n % unlocked]
    }
    pub fn boss(self, minute: u32) -> Option<EnemyKind> {
        use EnemyKind::*;
        let i = match minute {
            3 => 0,
            6 => 1,
            10 => 2,
            _ => return None,
        };
        Some(match self {
            Self::Fields => [MooseBoss, BearBoss, HarvestReaper][i],
            Self::Campus => [HuskyBoss, ScooterBoss, MascotBoss][i],
            Self::Downtown => [PoliceBoss, CartBoss, KegKing][i],
        })
    }
    pub fn spawn_near(self, player: Vec2, arena: Vec2, n: usize, radius: f32) -> Option<Vec2> {
        let obstacles = self.obstacles();
        // PALOUSE_RANDOM_SPAWNS_V016: mix local-ring and map-wide samples.
        let margin = Vec2::splat(radius + 10.0);
        if arena.x > 2.0 * margin.x && arena.y > 2.0 * margin.y {
            for _attempt in 0..64 {
                let p = if macroquad::rand::gen_range(0, 4) != 0 {
                    let a = macroquad::rand::gen_range(0.0f32, std::f32::consts::TAU);
                    let d = macroquad::rand::gen_range(440.0f32, 1050.0f32);
                    player + vec2(a.cos(), a.sin()) * d
                } else {
                    vec2(
                        macroquad::rand::gen_range(margin.x, arena.x - margin.x),
                        macroquad::rand::gen_range(margin.y, arena.y - margin.y),
                    )
                };
                if p.x < margin.x
                    || p.y < margin.y
                    || p.x > arena.x - margin.x
                    || p.y > arena.y - margin.y
                    || p.distance(player) < 390.0
                {
                    continue;
                }
                if obstacles.iter().all(|o| {
                    let r = o.bounds;
                    !contains(
                        Rect::new(
                            r.x - radius - 6.0,
                            r.y - radius - 6.0,
                            r.w + 2.0 * radius + 12.0,
                            r.h + 2.0 * radius + 12.0,
                        ),
                        p,
                    )
                }) {
                    return Some(p);
                }
            }
        }
        for attempt in 0..24 {
            let a = (n as f32 * 2.399963 + attempt as f32 * 0.71) % std::f32::consts::TAU;
            let dist = 520.0 + (attempt % 3) as f32 * 80.0;
            let margin = Vec2::splat(radius + 10.0);
            let p = (player + vec2(a.cos(), a.sin()) * dist).clamp(margin, arena - margin);
            if p.distance(player) < 390.0 {
                continue;
            }
            if obstacles.iter().all(|o| {
                let r = o.bounds;
                !contains(
                    Rect::new(
                        r.x - radius,
                        r.y - radius,
                        r.w + radius * 2.0,
                        r.h + radius * 2.0,
                    ),
                    p,
                )
            }) {
                return Some(p);
            }
        }
        let mut best = None;
        for ix in 1..16 {
            for iy in 1..12 {
                let p = vec2(arena.x * ix as f32 / 16.0, arena.y * iy as f32 / 12.0);
                let clear = obstacles.iter().all(|o| {
                    let r = o.bounds;
                    !contains(
                        Rect::new(
                            r.x - radius,
                            r.y - radius,
                            r.w + radius * 2.0,
                            r.h + radius * 2.0,
                        ),
                        p,
                    )
                });
                if clear
                    && p.distance(player) >= 390.0
                    && best.is_none_or(|old: Vec2| p.distance(player) < old.distance(player))
                {
                    best = Some(p);
                }
            }
        }
        best
    }
    pub fn obstacles(self) -> Vec<Scenery> {
        let mut result: Vec<Scenery> = self
            .landmarks()
            .iter()
            .map(|l| Scenery {
                kind: match l.style {
                    Style::Tree => SceneryKind::Tree,
                    Style::Rock => SceneryKind::Rock,
                    _ => SceneryKind::Building,
                },
                bounds: l.bounds,
            })
            .collect();
        if self == Self::Downtown {
            // The two bridges leave walkable connections across the river.
            for r in RIVER_BLOCKS {
                result.push(Scenery {
                    kind: SceneryKind::Rock,
                    bounds: *r,
                });
            }
        }
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Barn,
    Silo,
    Farmhouse,
    Tree,
    Rock,
    ClockTower,
    Thompson,
    Academic,
    Glass,
    Stadium,
    Shop,
    Flatiron,
    Library,
    Visitor,
    Shiki,
}
#[derive(Debug, Clone, Copy)]
pub struct Landmark {
    pub name: &'static str,
    pub style: Style,
    pub bounds: Rect,
}
const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
const fn mark(name: &'static str, style: Style, x: f32, y: f32, w: f32, h: f32) -> Landmark {
    Landmark {
        name,
        style,
        bounds: rect(x, y, w, h),
    }
}

const FIELDS: &[Landmark] = &[
    mark("Red barn", Style::Barn, 2070.0, 850.0, 230.0, 145.0),
    mark("Grain silo", Style::Silo, 2340.0, 835.0, 65.0, 90.0),
    mark("Farmhouse", Style::Farmhouse, 2510.0, 840.0, 135.0, 110.0),
    mark("Equipment shed", Style::Barn, 450.0, 1670.0, 170.0, 105.0),
    mark("", Style::Tree, 1990.0, 790.0, 60.0, 55.0),
    mark("", Style::Tree, 2450.0, 780.0, 65.0, 60.0),
    mark("", Style::Tree, 2670.0, 900.0, 60.0, 55.0),
    mark("", Style::Tree, 600.0, 550.0, 75.0, 65.0),
    mark("", Style::Tree, 690.0, 620.0, 60.0, 60.0),
    mark("", Style::Tree, 850.0, 1830.0, 75.0, 70.0),
    mark("", Style::Tree, 910.0, 1900.0, 55.0, 55.0),
    mark("", Style::Tree, 2700.0, 1700.0, 80.0, 65.0),
    mark("", Style::Rock, 350.0, 1510.0, 52.0, 36.0),
    mark("", Style::Rock, 1980.0, 440.0, 46.0, 33.0),
    mark("", Style::Rock, 2790.0, 2040.0, 75.0, 48.0),
    mark("", Style::Rock, 1060.0, 2060.0, 45.0, 34.0),
    // PALOUSE_BUILDINGS_V016
    mark("Machine shed", Style::Barn, 275.0, 400.0, 200.0, 130.0),
    mark("Grain storage", Style::Silo, 2760.0, 710.0, 65.0, 90.0),
    mark(
        "Farm equipment barn",
        Style::Barn,
        2660.0,
        1900.0,
        205.0,
        110.0,
    ),
    mark("Farmstead", Style::Farmhouse, 1250.0, 1750.0, 170.0, 120.0),
];
const CAMPUS: &[Landmark] = &[
    mark(
        "Bryan Hall / Clock Tower",
        Style::ClockTower,
        210.0,
        790.0,
        350.0,
        270.0,
    ),
    mark(
        "Holland Library",
        Style::Library,
        720.0,
        720.0,
        310.0,
        310.0,
    ),
    mark(
        "Terrell Library",
        Style::Library,
        1090.0,
        740.0,
        270.0,
        275.0,
    ),
    mark(
        "CUB / The Bookie",
        Style::Glass,
        1510.0,
        790.0,
        475.0,
        300.0,
    ),
    mark(
        "Martin Stadium / Gesa Field",
        Style::Stadium,
        2090.0,
        490.0,
        780.0,
        590.0,
    ),
    mark("Bohler Gym", Style::Academic, 1460.0, 270.0, 355.0, 250.0),
    mark(
        "Hollingbery Fieldhouse",
        Style::Academic,
        1870.0,
        260.0,
        360.0,
        160.0,
    ),
    mark("Todd Hall", Style::Academic, 940.0, 1450.0, 360.0, 255.0),
    mark("Smith CUE", Style::Glass, 1500.0, 1440.0, 345.0, 260.0),
    mark(
        "Jordan Schnitzer Museum",
        Style::Glass,
        2140.0,
        1420.0,
        300.0,
        210.0,
    ),
    mark("Fine Arts", Style::Academic, 2510.0, 1510.0, 335.0, 250.0),
    mark(
        "Smith Center Garage",
        Style::Library,
        1970.0,
        1800.0,
        455.0,
        260.0,
    ),
    mark("", Style::Tree, 620.0, 1060.0, 55.0, 55.0),
    mark("", Style::Tree, 1140.0, 1100.0, 55.0, 55.0),
    mark("", Style::Tree, 360.0, 1390.0, 65.0, 60.0),
    mark("", Style::Tree, 750.0, 1330.0, 55.0, 60.0),
    mark("", Style::Tree, 1370.0, 1370.0, 55.0, 55.0),
    mark("", Style::Tree, 1940.0, 1360.0, 55.0, 55.0),
    mark("", Style::Tree, 2650.0, 1330.0, 55.0, 55.0),
    mark("", Style::Tree, 820.0, 1850.0, 60.0, 55.0),
    // PALOUSE_BUILDINGS_V016
    mark("Thompson Hall", Style::Thompson, 90.0, 360.0, 260.0, 155.0),
    mark("Murrow East", Style::Academic, 85.0, 1430.0, 220.0, 190.0),
    mark(
        "Wilson-Short Hall",
        Style::Academic,
        485.0,
        1480.0,
        260.0,
        175.0,
    ),
    mark("Avery Hall", Style::Academic, 400.0, 1790.0, 285.0, 210.0),
    mark(
        "Carpenter Hall",
        Style::Academic,
        1020.0,
        1870.0,
        270.0,
        220.0,
    ),
    mark("Sloan Hall", Style::Academic, 1070.0, 2150.0, 265.0, 175.0),
    mark("Dana Hall", Style::Academic, 1530.0, 1850.0, 300.0, 230.0),
    mark(
        "Owen Science Library",
        Style::Library,
        1510.0,
        70.0,
        300.0,
        145.0,
    ),
    mark(
        "Lighty Student Services",
        Style::Glass,
        2580.0,
        95.0,
        260.0,
        245.0,
    ),
    mark("The Spark", Style::Glass, 2135.0, 2200.0, 270.0, 145.0),
    mark("Stevens Hall", Style::Academic, 90.0, 1900.0, 210.0, 235.0),
    mark("Honors Hall", Style::Academic, 550.0, 65.0, 300.0, 175.0),
    mark(
        "Elmina White Honors Hall Annex",
        Style::Academic,
        930.0,
        75.0,
        280.0,
        160.0,
    ),
];
const CAMPUS_PAVEMENT: &[Rect] = &[
    rect(0.0, 1160.0, 3200.0, 160.0),
    rect(2880.0, 0.0, 210.0, 2400.0),
    rect(0.0, 2180.0, 3200.0, 130.0),
    rect(1390.0, 0.0, 100.0, 2400.0),
    rect(1990.0, 0.0, 95.0, 1800.0),
    rect(0.0, 560.0, 2075.0, 95.0),
    rect(1900.0, 1780.0, 970.0, 400.0),
    rect(650.0, 650.0, 750.0, 430.0),
];
const DOWNTOWN: &[Landmark] = &[
    mark(
        "Shiki Hibachi Sushi / 100 E Main",
        Style::Shiki,
        200.0,
        760.0,
        310.0,
        290.0,
    ),
    mark(
        "Main Street storefronts",
        Style::Shop,
        590.0,
        760.0,
        380.0,
        290.0,
    ),
    mark(
        "Rico's / Main Street",
        Style::Shop,
        1020.0,
        760.0,
        355.0,
        290.0,
    ),
    mark("Town Centre", Style::Flatiron, 1740.0, 750.0, 300.0, 300.0),
    mark(
        "Pine Street shops",
        Style::Shop,
        2110.0,
        760.0,
        340.0,
        290.0,
    ),
    mark(
        "Brelsford WSU Visitor Center",
        Style::Visitor,
        2720.0,
        1330.0,
        360.0,
        275.0,
    ),
    mark(
        "Historic storefronts",
        Style::Shop,
        220.0,
        1390.0,
        390.0,
        275.0,
    ),
    mark(
        "Main Street shops",
        Style::Shop,
        670.0,
        1390.0,
        380.0,
        275.0,
    ),
    mark("Cafe row", Style::Shop, 1110.0, 1390.0, 260.0, 275.0),
    mark("Downtown shops", Style::Shop, 1750.0, 1390.0, 330.0, 275.0),
    mark("Audian Theatre", Style::Shop, 2140.0, 1390.0, 300.0, 275.0),
    mark(
        "Paradise Street shops",
        Style::Shop,
        330.0,
        1930.0,
        440.0,
        200.0,
    ),
    mark(
        "Brick apartments",
        Style::Academic,
        920.0,
        1930.0,
        390.0,
        235.0,
    ),
    mark(
        "Paradise Street storefronts",
        Style::Shop,
        1840.0,
        1930.0,
        480.0,
        210.0,
    ),
    mark("", Style::Tree, 310.0, 620.0, 60.0, 55.0),
    mark("", Style::Tree, 1060.0, 620.0, 60.0, 55.0),
    mark("", Style::Tree, 2220.0, 620.0, 55.0, 50.0),
    mark("", Style::Tree, 2570.0, 1550.0, 55.0, 50.0),
    // PALOUSE_BUILDINGS_V016
    mark(
        "Neill Public Library",
        Style::Library,
        150.0,
        80.0,
        300.0,
        235.0,
    ),
    mark(
        "Pullman Chamber / Visitor Information",
        Style::Shop,
        570.0,
        90.0,
        300.0,
        210.0,
    ),
    mark(
        "Railroad Square storefronts",
        Style::Shop,
        980.0,
        100.0,
        300.0,
        205.0,
    ),
    mark(
        "Historic Grand Avenue block",
        Style::Shop,
        1810.0,
        90.0,
        290.0,
        220.0,
    ),
    mark(
        "Downtown brick shops",
        Style::Shop,
        2160.0,
        90.0,
        280.0,
        220.0,
    ),
    mark(
        "Main Street corner shops",
        Style::Shop,
        2750.0,
        775.0,
        275.0,
        245.0,
    ),
];
const DOWNTOWN_PAVEMENT: &[Rect] = &[
    rect(0.0, 1080.0, 3200.0, 230.0),
    rect(1410.0, 0.0, 300.0, 2400.0),
    rect(0.0, 1740.0, 3200.0, 150.0),
    rect(2510.0, 0.0, 180.0, 2400.0),
    rect(0.0, 570.0, 3200.0, 55.0),
    rect(150.0, 700.0, 1250.0, 380.0),
    rect(1720.0, 700.0, 780.0, 380.0),
    rect(150.0, 1320.0, 1250.0, 410.0),
    rect(1720.0, 1320.0, 780.0, 410.0),
    rect(2700.0, 1310.0, 460.0, 390.0),
];
pub const RIVER_BLOCKS: &[Rect] = &[
    rect(0.0, 405.0, 1410.0, 130.0),
    rect(1710.0, 405.0, 800.0, 130.0),
    rect(2690.0, 405.0, 510.0, 130.0),
];
pub fn contains(r: Rect, p: Vec2) -> bool {
    p.x >= r.x && p.y >= r.y && p.x <= r.x + r.w && p.y <= r.y + r.h
}
pub fn intersects(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}
pub fn field_road(x: f32) -> f32 {
    super::environment::road_y(x * 0.5) * 2.0
}
pub fn field_edge(base: f32, x: f32) -> f32 {
    super::environment::field_edge(base, x * 0.5) * 2.0
}
pub fn grass(stage: Stage, p: Vec2) -> bool {
    if stage == Stage::Fields {
        (p.y - field_road(p.x)).abs() > 70.0
    } else {
        !stage.pavement().iter().any(|r| contains(*r, p))
            && !(stage == Stage::Downtown && p.y >= 390.0 && p.y <= 550.0)
    }
}
pub fn wheat(stage: Stage, p: Vec2) -> bool {
    stage == Stage::Fields
        && ((p.y >= field_edge(210.0, p.x) && p.y < field_edge(420.0, p.x))
            || (p.y >= field_edge(660.0, p.x) && p.y < field_edge(910.0, p.x)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_maps_have_clear_spawn_and_nonoverlapping_scenery() {
        for stage in [Stage::Fields, Stage::Campus, Stage::Downtown] {
            let scenery = stage.obstacles();
            assert!(scenery.len() > 10);
            for (i, a) in scenery.iter().enumerate() {
                let r = a.bounds;
                assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= 3200.0 && r.y + r.h <= 2400.0);
                assert!(!contains(r, vec2(1600.0, 1200.0)));
                for b in &scenery[i + 1..] {
                    assert!(
                        !intersects(r, b.bounds),
                        "{:?}: {:?} {:?}",
                        stage,
                        r,
                        b.bounds
                    );
                }
            }
        }
    }
    #[test]
    fn stage_rosters_and_bosses_are_distinct() {
        assert_eq!(Stage::Fields.regular(2, 1), EnemyKind::Coyote);
        assert_eq!(Stage::Campus.regular(2, 1), EnemyKind::Husky);
        assert_eq!(Stage::Downtown.regular(2, 1), EnemyKind::Police);
        assert_eq!(Stage::Fields.boss(10), Some(EnemyKind::HarvestReaper));
        assert_eq!(Stage::Campus.boss(10), Some(EnemyKind::MascotBoss));
        assert_eq!(Stage::Downtown.boss(10), Some(EnemyKind::KegKing));
    }
    #[test]
    fn paved_areas_and_river_do_not_grow_grass() {
        assert!(!grass(Stage::Campus, vec2(1600.0, 1200.0)));
        assert!(!grass(Stage::Downtown, vec2(700.0, 470.0)));
        assert!(grass(Stage::Fields, vec2(1600.0, 350.0)));
    }
}

#[cfg(test)]
#[test]
fn palouse_ten_minute_schedule_regression() {
    assert_eq!(super::enemy::RUN_SECONDS, 600.0);
    for stage in [Stage::Fields, Stage::Campus, Stage::Downtown] {
        for minute in [3, 6, 10] {
            assert!(stage.boss(minute).is_some());
        }
        for minute in [5, 9, 15] {
            assert!(stage.boss(minute).is_none());
        }
    }
}

#[cfg(test)]
mod palouse_random_spawn_v016_tests {
    use super::*;
    #[test]
    fn random_spawn_samples_are_clear_and_varied() {
        for stage in [Stage::Campus, Stage::Downtown, Stage::Fields] {
            let player = vec2(1600.0, 1200.0);
            let arena = vec2(3200.0, 2400.0);
            let mut samples = Vec::new();
            for n in 0..48 {
                let p = stage
                    .spawn_near(player, arena, n, 18.0)
                    .expect("clear spawn");
                assert!(p.distance(player) >= 389.9);
                assert!(p.x >= 18.0 && p.y >= 18.0 && p.x <= 3182.0 && p.y <= 2382.0);
                for o in stage.obstacles() {
                    let r = o.bounds;
                    assert!(!contains(
                        Rect::new(r.x - 18.0, r.y - 18.0, r.w + 36.0, r.h + 36.0),
                        p
                    ));
                }
                samples.push((p.x.to_bits(), p.y.to_bits()));
            }
            samples.sort();
            samples.dedup();
            assert!(samples.len() >= 24);
        }
    }
}

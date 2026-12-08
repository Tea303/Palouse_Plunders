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
    mark("Honors Hall", Style::Academic, 165.0, 470.0, 160.0, 145.0),
    mark(
        "McCroskey Hall",
        Style::Academic,
        515.0,
        400.0,
        130.0,
        135.0,
    ),
    mark("Thompson Hall", Style::Thompson, 490.0, 690.0, 145.0, 185.0),
    mark("Goertzen Hall", Style::Academic, 420.0, 925.0, 170.0, 125.0),
    mark("Morrill Hall", Style::Academic, 520.0, 1100.0, 130.0, 110.0),
    mark("Murrow Hall", Style::Academic, 720.0, 855.0, 205.0, 195.0),
    mark("Avery Hall", Style::Academic, 825.0, 505.0, 205.0, 105.0),
    mark("Bryan Hall", Style::ClockTower, 1000.0, 665.0, 165.0, 210.0),
    mark(
        "Kimbrough Hall",
        Style::Academic,
        1050.0,
        265.0,
        205.0,
        175.0,
    ),
    mark(
        "Van Doren Hall",
        Style::Academic,
        1190.0,
        510.0,
        125.0,
        105.0,
    ),
    mark(
        "Holland Library",
        Style::Library,
        1320.0,
        665.0,
        190.0,
        300.0,
    ),
    mark(
        "Terrell Library",
        Style::Library,
        1550.0,
        785.0,
        145.0,
        180.0,
    ),
    mark(
        "CUB / The Bookie",
        Style::Glass,
        1740.0,
        795.0,
        430.0,
        230.0,
    ),
    mark("Bohler Gym", Style::Academic, 1850.0, 195.0, 230.0, 220.0),
    mark(
        "Hollingbery Fieldhouse",
        Style::Academic,
        2140.0,
        130.0,
        155.0,
        285.0,
    ),
    mark("Smith Gym", Style::Academic, 1320.0, 180.0, 165.0, 180.0),
    mark(
        "Cougar Football Complex",
        Style::Academic,
        2235.0,
        490.0,
        125.0,
        210.0,
    ),
    mark(
        "Martin Stadium / Gesa Field",
        Style::Stadium,
        2405.0,
        420.0,
        455.0,
        480.0,
    ),
    mark(
        "College Hall",
        Style::Academic,
        1240.0,
        1245.0,
        220.0,
        120.0,
    ),
    mark(
        "Wilson-Short Hall",
        Style::Academic,
        1735.0,
        1250.0,
        190.0,
        145.0,
    ),
    mark(
        "Jordan Schnitzer Museum",
        Style::Glass,
        1970.0,
        1250.0,
        155.0,
        150.0,
    ),
    mark("Smith CUE", Style::Glass, 1950.0, 1470.0, 230.0, 240.0),
    mark(
        "Fine Arts Center",
        Style::Academic,
        2260.0,
        1360.0,
        300.0,
        230.0,
    ),
    mark("Todd Hall", Style::Academic, 1290.0, 1430.0, 350.0, 235.0),
    mark(
        "Johnson Tower",
        Style::Academic,
        1690.0,
        1450.0,
        185.0,
        195.0,
    ),
    mark(
        "Eastlick Hall",
        Style::Academic,
        710.0,
        1370.0,
        190.0,
        200.0,
    ),
    mark("Heald Hall", Style::Academic, 720.0, 1620.0, 215.0, 110.0),
    mark("Fulmer Hall", Style::Academic, 1260.0, 1735.0, 290.0, 125.0),
    mark(
        "Carpenter Hall",
        Style::Academic,
        180.0,
        1390.0,
        190.0,
        165.0,
    ),
    mark("Daggy Hall", Style::Academic, 420.0, 1425.0, 200.0, 250.0),
    mark("Sloan Hall", Style::Academic, 190.0, 880.0, 150.0, 260.0),
    mark("Dana Hall", Style::Academic, 190.0, 1180.0, 150.0, 140.0),
    mark(
        "Webster Hall",
        Style::Academic,
        1460.0,
        1950.0,
        250.0,
        175.0,
    ),
    mark(
        "Cleveland Hall",
        Style::Academic,
        610.0,
        1905.0,
        245.0,
        135.0,
    ),
    mark("The Spark", Style::Glass, 805.0, 2150.0, 205.0, 155.0),
    mark(
        "Owen Science Library",
        Style::Library,
        1800.0,
        1950.0,
        210.0,
        160.0,
    ),
    mark(
        "Stevens Hall",
        Style::Academic,
        1030.0,
        1915.0,
        160.0,
        125.0,
    ),
    mark(
        "Lighty Student Services",
        Style::Glass,
        2750.0,
        1230.0,
        210.0,
        220.0,
    ),
    mark(
        "French Administration",
        Style::Academic,
        2740.0,
        1510.0,
        240.0,
        165.0,
    ),
    mark(
        "Chinook Student Center",
        Style::Academic,
        710.0,
        190.0,
        260.0,
        210.0,
    ),
    mark(
        "Stimson Hall",
        Style::Academic,
        1070.0,
        2120.0,
        200.0,
        110.0,
    ),
    mark(
        "Smith Center Garage",
        Style::Library,
        2050.0,
        1780.0,
        220.0,
        150.0,
    ),
    mark("", Style::Tree, 110.0, 250.0, 42.0, 36.0),
    mark("", Style::Tree, 350.0, 440.0, 42.0, 36.0),
    mark("", Style::Tree, 660.0, 590.0, 42.0, 36.0),
    mark("", Style::Tree, 825.0, 690.0, 42.0, 36.0),
    mark("", Style::Tree, 1175.0, 975.0, 42.0, 36.0),
    mark("", Style::Tree, 2700.0, 100.0, 42.0, 36.0),
    mark("", Style::Tree, 2840.0, 250.0, 42.0, 36.0),
    mark("", Style::Tree, 111.0, 680.0, 42.0, 36.0),
    mark("", Style::Tree, 95.0, 1700.0, 42.0, 36.0),
    mark("", Style::Tree, 640.0, 1280.0, 42.0, 36.0),
    mark("", Style::Tree, 2460.0, 1800.0, 42.0, 36.0),
    mark("", Style::Tree, 2730.0, 2010.0, 42.0, 36.0),
    mark("", Style::Tree, 2050.0, 2170.0, 42.0, 36.0),
    mark("", Style::Tree, 3080.0, 2200.0, 42.0, 36.0),
    mark("", Style::Tree, 3050.0, 900.0, 42.0, 36.0),
    mark("", Style::Tree, 460.0, 2100.0, 42.0, 36.0),
    mark("", Style::Tree, 120.0, 2210.0, 42.0, 36.0),
    mark("", Style::Tree, 1610.0, 2200.0, 42.0, 36.0),
    mark("", Style::Tree, 2340.0, 2010.0, 42.0, 36.0),
    mark("", Style::Tree, 520.0, 1900.0, 42.0, 36.0),
];
const CAMPUS_PAVEMENT: &[Rect] = &[
    rect(980., 1060., 1410., 170.),
    rect(2920., 0., 130., 2400.),
    rect(370., 80., 95., 2320.),
    rect(90., 1810., 2100., 100.),
    rect(2350., 1030., 850., 130.),
    rect(2140., 1170., 95., 570.),
    rect(1165., 620., 110., 600.),
    rect(1510., 665., 210., 380.),
    rect(1550., 1140., 150., 285.),
    rect(950., 1260., 110., 530.),
];
const DOWNTOWN: &[Landmark] = &[
    mark("Pullman Depot", Style::Academic, 160.0, 100.0, 310.0, 210.0),
    mark(
        "Railroad storefronts",
        Style::Shop,
        780.0,
        100.0,
        370.0,
        190.0,
    ),
    mark("Riverfront shops", Style::Shop, 1250.0, 100.0, 330.0, 190.0),
    mark(
        "Historic brick block",
        Style::Shop,
        1850.0,
        100.0,
        360.0,
        200.0,
    ),
    mark("Railroad Square", Style::Shop, 2250.0, 100.0, 220.0, 200.0),
    mark(
        "Neill Public Library",
        Style::Library,
        125.0,
        690.0,
        355.0,
        300.0,
    ),
    mark(
        "Grand Avenue shops",
        Style::Shop,
        750.0,
        710.0,
        225.0,
        300.0,
    ),
    mark(
        "Shiki Hibachi Sushi",
        Style::Shiki,
        1020.0,
        760.0,
        245.0,
        260.0,
    ),
    mark(
        "Main Street storefronts",
        Style::Shop,
        1320.0,
        760.0,
        220.0,
        260.0,
    ),
    mark("Audian Theatre", Style::Shop, 1690.0, 725.0, 255.0, 310.0),
    mark("Pups & Cups", Style::Shop, 1990.0, 760.0, 230.0, 260.0),
    mark(
        "Pine Street shops",
        Style::Shop,
        2255.0,
        760.0,
        200.0,
        260.0,
    ),
    mark(
        "Brelsford WSU Visitor Center",
        Style::Visitor,
        2740.0,
        760.0,
        350.0,
        275.0,
    ),
    mark(
        "Historic Main Street block",
        Style::Shop,
        150.0,
        1390.0,
        330.0,
        275.0,
    ),
    mark(
        "Rico's Public House",
        Style::Shop,
        1170.0,
        1390.0,
        270.0,
        275.0,
    ),
    mark("Neill's Flowers", Style::Shop, 1490.0, 1390.0, 210.0, 275.0),
    mark("Town Centre", Style::Flatiron, 1750.0, 1390.0, 280.0, 275.0),
    mark("Downtown shops", Style::Shop, 2080.0, 1390.0, 360.0, 275.0),
    mark(
        "Main Street corner shops",
        Style::Shop,
        2740.0,
        1390.0,
        300.0,
        275.0,
    ),
    mark(
        "Paradise Street shops",
        Style::Shop,
        150.0,
        1930.0,
        330.0,
        230.0,
    ),
    mark(
        "Brick apartments",
        Style::Academic,
        800.0,
        1930.0,
        350.0,
        235.0,
    ),
    mark(
        "Paradise Street storefronts",
        Style::Shop,
        1330.0,
        1930.0,
        360.0,
        210.0,
    ),
    mark("Black Cypress", Style::Shop, 1820.0, 1930.0, 250.0, 210.0),
    mark("Hotel McCoy", Style::Academic, 2210.0, 1930.0, 235.0, 225.0),
    mark("", Style::Tree, 90.0, 580.0, 42.0, 36.0),
    mark("", Style::Tree, 780.0, 600.0, 42.0, 36.0),
    mark("", Style::Tree, 1170.0, 570.0, 42.0, 36.0),
    mark("", Style::Tree, 1630.0, 575.0, 42.0, 36.0),
    mark("", Style::Tree, 2080.0, 575.0, 42.0, 36.0),
    mark("", Style::Tree, 2350.0, 580.0, 42.0, 36.0),
    mark("", Style::Tree, 2800.0, 580.0, 42.0, 36.0),
    mark("", Style::Tree, 3070.0, 570.0, 42.0, 36.0),
    mark("", Style::Tree, 60.0, 1840.0, 42.0, 36.0),
    mark("", Style::Tree, 3090.0, 1860.0, 42.0, 36.0),
    mark("", Style::Tree, 110.0, 2210.0, 42.0, 36.0),
    mark("", Style::Tree, 2480.0, 2200.0, 42.0, 36.0),
];
const DOWNTOWN_PAVEMENT: &[Rect] = &[
    rect(0., 1080., 3200., 230.),
    rect(520., 0., 190., 2400.),
    rect(0., 1740., 3200., 150.),
    rect(2510., 0., 180., 2400.),
    rect(0., 570., 3200., 55.),
    rect(750., 700., 1730., 380.),
    rect(750., 1320., 1730., 410.),
    rect(2700., 700., 460., 1030.),
];
pub const RIVER_BLOCKS: &[Rect] = &[
    rect(0.0, 405.0, 520.0, 130.0),
    rect(710.0, 405.0, 1800.0, 130.0),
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

#[cfg(test)]
mod palouse_v019_map_tests {
    use super::*;
    fn bounds(stage: Stage, name: &str) -> Rect {
        stage
            .landmarks()
            .iter()
            .find(|l| l.name.contains(name))
            .unwrap()
            .bounds
    }
    #[test]
    fn real_world_landmark_order_and_open_spawn() {
        let bryan = bounds(Stage::Campus, "Bryan Hall");
        let thompson = bounds(Stage::Campus, "Thompson Hall");
        let library = bounds(Stage::Campus, "Holland Library");
        let cub = bounds(Stage::Campus, "CUB");
        let stadium = bounds(Stage::Campus, "Martin Stadium");
        let museum = bounds(Stage::Campus, "Jordan Schnitzer");
        assert!(
            thompson.x < bryan.x && bryan.x < library.x && library.x < cub.x && cub.x < stadium.x
        );
        assert!(cub.y > stadium.y && museum.y > cub.y + cub.h);
        let shiki = bounds(Stage::Downtown, "Shiki");
        let ricos = bounds(Stage::Downtown, "Rico");
        let audian = bounds(Stage::Downtown, "Audian");
        let visitor = bounds(Stage::Downtown, "Visitor Center");
        assert!(shiki.x < ricos.x && ricos.x < audian.x && audian.x < visitor.x);
        for stage in [Stage::Campus, Stage::Downtown] {
            assert!(
                !stage
                    .obstacles()
                    .iter()
                    .any(|o| contains(o.bounds, vec2(1600., 1200.)))
            );
        }
    }
}

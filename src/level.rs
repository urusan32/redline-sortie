//! The level layout, read from a Tiled map.

use crate::game_file;
use glam::{Vec2, vec2};
use std::{collections::HashMap, io::Cursor, path::Path};
use tiled::{LayerType, Loader, ObjectShape, PropertyValue, ResourceReader};

/// A polyline measured by distance along it.
#[derive(Clone, Debug, Default)]
pub struct Route {
    pub points: Vec<Vec2>,
    pub length: f32,
}

impl Route {
    pub fn new(points: Vec<Vec2>) -> Self {
        let length = points.windows(2).map(|w| w[0].distance(w[1])).sum();
        Self { points, length }
    }

    /// Position and direction at `d` units from the start.
    pub fn at(&self, d: f32) -> (Vec2, Vec2) {
        let mut left = d.clamp(0.0, self.length);
        let mut last = (self.points[0], Vec2::X);
        for w in self.points.windows(2) {
            let (step, len) = (w[1] - w[0], w[0].distance(w[1]));
            if len <= 0.0 {
                continue;
            }
            let dir = step / len;
            if left <= len {
                return (w[0] + dir * left, dir);
            }
            left -= len;
            last = (w[1], dir);
        }
        last
    }
}

#[derive(Clone, Debug)]
pub struct Placement {
    pub name: String,
    pub pos: Vec2,
}

#[derive(Clone, Debug)]
pub struct BuggyPlacement {
    pub path: String,
    /// Fraction of the way along its patrol.
    pub at: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Level {
    pub width: usize,
    pub height: usize,
    pub tile: f32,
    /// Tile ids per layer, row by row. `None` is an empty cell.
    pub ground: Vec<Option<u32>>,
    pub overlay: Vec<Option<u32>>,
    pub pads: Vec<Placement>,
    pub flak: Vec<Placement>,
    pub bays: Vec<Placement>,
    pub mast: Vec2,
    /// Every other enemy site, by its type in the map.
    pub sites: Vec<(String, Vec2)>,
    pub props: Vec<Placement>,
    pub buggies: Vec<BuggyPlacement>,
    pub routes: HashMap<String, Route>,
}

struct Files;

impl ResourceReader for Files {
    type Resource = Cursor<Vec<u8>>;
    type Error = std::io::Error;

    fn read_from(&mut self, path: &Path) -> Result<Self::Resource, Self::Error> {
        let bytes = match path.file_name().and_then(|n| n.to_str()) {
            Some("varn.tmx") => game_file!("assets/maps/varn.tmx"),
            Some("terrain.tsx") => game_file!("assets/maps/terrain.tsx"),
            _ => return Err(std::io::Error::new(std::io::ErrorKind::NotFound, path.display().to_string())),
        };
        Ok(Cursor::new(bytes))
    }
}

/// What a tile is made of, for how it takes a bomb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Soil,
    Forest,
    Rock,
    Tarmac,
    Water,
    Bridge,
}

const BRIDGE: u32 = 122;

impl Level {
    /// The tile holding a point, if it is on the map.
    pub fn tile_at(&self, p: Vec2) -> Option<usize> {
        let (x, y) = ((p.x / self.tile).floor(), (p.y / self.tile).floor());
        let on = x >= 0.0 && y >= 0.0 && x < self.width as f32 && y < self.height as f32;
        on.then(|| y as usize * self.width + x as usize)
    }

    pub fn tile_centre(&self, i: usize) -> Vec2 {
        (vec2((i % self.width) as f32, (i / self.width) as f32) + 0.5) * self.tile
    }

    /// Reads the tileset's layout: 16 tiles a row, in the order `gen_art.py`
    /// gives. In a corner set, the low four bits say which corners are filled.
    pub fn surface(&self, i: usize) -> Surface {
        let filled = |id: u32| (id % 16).count_ones() >= 3;
        match self.overlay[i] {
            Some(BRIDGE) => return Surface::Bridge,
            Some(id) if id / 16 == 5 && filled(id) => return Surface::Tarmac,
            _ => {}
        }
        match self.ground[i] {
            Some(id @ 0..=31) if filled(id) => Surface::Water,
            Some(120 | 121) => Surface::Water,
            Some(id @ 32..=47) if filled(id) => Surface::Forest,
            Some(118 | 119) => Surface::Forest,
            Some(16..=31 | 64..=79 | 115..=117) => Surface::Rock,
            _ => Surface::Soil,
        }
    }

    /// Panics if the map is missing something the mission needs.
    pub fn load() -> Self {
        let map = Loader::with_reader(Files).load_tmx_map("varn.tmx").expect("varn.tmx should load");
        let mut level = Level {
            width: map.width as usize,
            height: map.height as usize,
            tile: map.tile_width as f32,
            ..Default::default()
        };
        let mut mast = None;
        for layer in map.layers() {
            match layer.layer_type() {
                LayerType::Tiles(tiles) => {
                    let cells = (0..map.height as i32)
                        .flat_map(|y| (0..map.width as i32).map(move |x| (x, y)))
                        .map(|(x, y)| tiles.get_tile(x, y).map(|t| t.id()))
                        .collect();
                    match layer.name.as_str() {
                        "ground" => level.ground = cells,
                        "overlay" => level.overlay = cells,
                        other => panic!("varn.tmx: unknown tile layer '{other}'"),
                    }
                }
                LayerType::Objects(objects) => {
                    for o in objects.objects() {
                        let at = Placement { name: o.name.clone(), pos: vec2(o.x, o.y) };
                        match o.user_type.as_str() {
                            "pad" => level.pads.push(at),
                            "flak" => level.flak.push(at),
                            "bay" => level.bays.push(at),
                            "mast" => mast = Some(at.pos),
                            "battery" | "gun" | "sam" | "fuel" | "scrap" | "generator" => {
                                level.sites.push((o.user_type.clone(), at.pos));
                            }
                            "prop" => level.props.push(at),
                            "buggy" => {
                                let path = match o.properties.get("path") {
                                    Some(PropertyValue::StringValue(s)) => s.clone(),
                                    _ => panic!("varn.tmx: {} needs a 'path' property", o.name),
                                };
                                let frac = match o.properties.get("at") {
                                    Some(PropertyValue::FloatValue(f)) => *f,
                                    _ => 0.0,
                                };
                                level.buggies.push(BuggyPlacement { path, at: frac });
                            }
                            "path" => {
                                let ObjectShape::Polyline { points } = &o.shape else {
                                    panic!("varn.tmx: path {} must be a polyline", o.name)
                                };
                                let pts = points.iter().map(|&(x, y)| at.pos + vec2(x, y)).collect();
                                level.routes.insert(o.name.clone(), Route::new(pts));
                            }
                            other => panic!("varn.tmx: {} has unknown type '{other}'", o.name),
                        }
                    }
                }
                _ => {}
            }
        }
        level.mast = mast.expect("varn.tmx needs a radar mast");
        for name in ["river", "convoy"].into_iter().chain(level.buggies.iter().map(|b| b.path.as_str())) {
            assert!(level.routes.contains_key(name), "varn.tmx has no path called '{name}'");
        }
        assert!(!level.bays.is_empty(), "varn.tmx needs a launch bay");
        assert!(level.pads.iter().any(|p| p.name != "forward"), "varn.tmx needs a home pad");
        level
    }

    pub fn size(&self) -> Vec2 {
        vec2(self.width as f32, self.height as f32) * self.tile
    }

    /// The river's x position at a given y.
    pub fn river_x(&self, y: f32) -> f32 {
        let pts = &self.routes["river"].points;
        for w in pts.windows(2) {
            if y >= w[0].y && y <= w[1].y {
                let t = (y - w[0].y) / (w[1].y - w[0].y).max(1e-3);
                return w[0].x + (w[1].x - w[0].x) * t;
            }
        }
        if y < pts[0].y { pts[0].x } else { pts[pts.len() - 1].x }
    }
}

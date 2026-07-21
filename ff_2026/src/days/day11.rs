use std::collections::{HashMap, HashSet};
use crate::FFResult;

pub fn solve_part1(input: &String) -> FFResult {
    let trees = get_trees(input);
    let mut total_bio_mass = 0;

    // Grow every tree in a space of its own:
    for tree_idx in 0..trees.len() {
        let mut init_sprouts = vec![PlantedSprout{ pos: 0, dna_idx: tree_idx }];
        total_bio_mass += grow_trees(&trees, &mut init_sprouts);
    }

	FFResult::Num(total_bio_mass as u64)
}

pub fn solve_part2(input: &String) -> FFResult {
    let trees = get_trees(input);

    // Grow all trees together in a single configuration:
    let mut init_sprouts = Vec::from_iter((0..trees.len()).map(|tree_idx| PlantedSprout { pos: (tree_idx * 10) as i32, dna_idx: tree_idx }));
    let total_bio_mass = grow_trees(&trees, &mut init_sprouts);
    
	FFResult::Num(total_bio_mass as u64)
}

pub fn solve_part3(input: &String) -> FFResult {
	let trees = get_trees(input);

    // Grow all trees together in a single configuration thrice:
    let mut init_sprouts = Vec::from_iter((0..trees.len()).map(|tree_idx| PlantedSprout { pos: (tree_idx * 10) as i32, dna_idx: tree_idx }));
    grow_trees(&trees, &mut init_sprouts);
    grow_trees(&trees, &mut init_sprouts);
    let total_bio_mass = grow_trees(&trees, &mut init_sprouts);
    
	FFResult::Num(total_bio_mass as u64)
}

// Configuration for a single sprout's growth:
struct SproutDNA {
    top: Option<u8>,
    left: Option<u8>,
    right: Option<u8>,
}

// Full DNA configuration for a tree's growth
struct TreeDNA {
    dna_conf: HashMap<u8, SproutDNA>,
}

impl TreeDNA {
    fn get_sprout_dna(&self, id: u8) -> &SproutDNA {
        self.dna_conf.get(&id).unwrap()
    }
}

// Initial configuration of a tree planted as a single sprout at the given position
// Every tree starts with a sprout of id=00
struct PlantedSprout {
    pos: i32,
    dna_idx: usize,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct SproutPosition {
    x: i32,
    y: usize,
}

struct Sprout {
    pos: SproutPosition,
    id: u8,
    tree_idx: usize,
}

impl Sprout {
    fn from(grown_sprout: GrowingSprout, pos: SproutPosition) -> Self {
        Self { pos, id: grown_sprout.id, tree_idx: grown_sprout.tree_idx }
    }

    fn grow(&self, dna: &SproutDNA, new_sprouts: &mut HashMap<SproutPosition, GrowingSprout>) {
        let mut add_sprout = |growth: Option<u8>, new_pos: SproutPosition| {
            if let Some(new_sprout_id) = growth {
                new_sprouts.entry(new_pos)
                    .and_modify(|grown_sprout| {
                        if grown_sprout.tree_idx == self.tree_idx && grown_sprout.id < new_sprout_id { 
                            grown_sprout.id = new_sprout_id;
                        // Can not grow into positions of other trees: first tree by index wins
                        } else if grown_sprout.tree_idx > self.tree_idx {
                            grown_sprout.tree_idx = self.tree_idx;
                            grown_sprout.id = new_sprout_id;
                        }})
                    .or_insert(GrowingSprout { id: new_sprout_id, tree_idx: self.tree_idx });
            }
        };

        add_sprout(dna.left, SproutPosition { x: self.pos.x - 1, y: self.pos.y });
        add_sprout(dna.right, SproutPosition { x: self.pos.x + 1, y: self.pos.y });
        add_sprout(dna.top, SproutPosition { x: self.pos.x, y: self.pos.y + 1 });
    }
}

struct GrowingSprout {
    id: u8,
    tree_idx: usize,
}

fn get_trees(input: &str) -> Vec<TreeDNA> {
    let mut lines = input.lines();
    
    let mut trees = Vec::new();
    while let Some(top_line) = lines.next() {
        let bottom_line = lines.next().unwrap();

        // Every two lines together form a DNA configuration
        let mut dna_conf = HashMap::new();

        let mut top_iter = top_line.trim().split_ascii_whitespace();
        let mut bot_iter = bottom_line.trim().split_ascii_whitespace();

        while let Some(top) = top_iter.next() {
            let left = bot_iter.next().unwrap();
            let dna_id = bot_iter.next().unwrap();
            let right = bot_iter.next().unwrap();

            dna_conf.insert(dna_id.parse::<u8>().unwrap(), SproutDNA {
                top: top.parse::<u8>().ok(),
                left: left.parse::<u8>().ok(),
                right: right.parse::<u8>().ok(),
            });
        }

        trees.push(TreeDNA { dna_conf });
        lines.next(); // skip the empty line
    }

    trees
}

fn grow_trees(tree_dna: &Vec<TreeDNA>, init_sprouts: &mut Vec<PlantedSprout>) -> u64 {
    let mut trees_idx_alive = HashSet::<usize>::from_iter(0..init_sprouts.len());

    let mut sprouts = Vec::from_iter(init_sprouts.iter().enumerate()
        .map(|(i, s)| Sprout {
            pos: SproutPosition { x: s.pos, y: 1 },
            id: 0,
            tree_idx: i
        }));

    let mut stems = HashMap::new();

    // If a tree dies, add all their remaining sprouts in here
    // -> cannot be added to stems as to not block sunlight, but needs to block other trees to grow in that place
    // -> Also track which dna configuration they originated from for the next generation
    let mut dead_sprouts = HashMap::new();

    for tree_age in 1..=100 { // a tree growths for max. 100 years
        let mut new_sprouts = HashMap::new();

        for s in sprouts.into_iter() {
            let tree_dna_index: usize = init_sprouts[s.tree_idx].dna_idx;

            if !trees_idx_alive.contains(&s.tree_idx) {
                dead_sprouts.insert(s.pos, tree_dna_index);
                continue;
            }

            // Create new sprouts:
            let dna = tree_dna[tree_dna_index].get_sprout_dna(s.id);
            s.grow(dna, &mut new_sprouts);

            // Old sprouts become stems:
            stems.insert(s.pos, s.tree_idx);
        }

        // Sprouts cannot grow in places where a stem or another tree's dead sprout already exists
        sprouts = new_sprouts.into_iter()
            .filter(|(sprout_pos, _)| !stems.contains_key(sprout_pos) && !dead_sprouts.contains_key(sprout_pos))
            .map(|(sprout_pos, grown_sprout)| Sprout::from(grown_sprout, sprout_pos))
            .collect();

        // At age 5 and older, check energy per tree:
        if tree_age >= 5 {
            let mut new_trees_idx_alive = HashSet::new();

            // For calculating energy produced, stems need to be organized by columns:
            let mut stems_by_col = HashMap::<i32, Vec<(usize, usize)>>::new();
            for (stem_pos, stem_tree_idx) in stems.iter() {
                // no filtering here, because stems of other trees also block sunlight
                stems_by_col.entry(stem_pos.x)
                    .and_modify(|col| col.push((stem_pos.y, *stem_tree_idx)))
                    .or_insert(vec![(stem_pos.y, *stem_tree_idx)]);
            }

            for &tree_idx in trees_idx_alive.iter() {
                let sprouts_and_stems = 
                    sprouts.iter().filter(|&sprout| sprout.tree_idx == tree_idx).count() + 
                    stems.iter().filter(|&(_, stem_tree_idx)| stem_tree_idx == &tree_idx).count();
                let energy_required = sprouts_and_stems * 3;

                let energy_produced: usize = stems_by_col.iter_mut()
                    .map(|(_, col)| {
                        col.sort_by(|(y1,_), (y2,_)| y1.cmp(&y2));
                        col.iter() 
                            .enumerate()
                            .map(|(i, (y, t))| {
                                if t == &tree_idx {
                                    let stems_above = col.len() - i - 1;
                                    if stems_above >= 3 {
                                        0
                                    } else {
                                        let effective_height = y.min(&10); // Height above 10 does not increase base energy gain
                                        effective_height * (3 - stems_above)
                                    }
                                } else {
                                    0 // Stem does not belong to current tree
                                }
                            })
                            .sum::<usize>()
                    })
                    .sum();

                if energy_required <= energy_produced {
                    new_trees_idx_alive.insert(tree_idx);
                }

            }

            trees_idx_alive = new_trees_idx_alive;
        }

        if trees_idx_alive.is_empty() {
            break;
        }
    }

    // After all trees are dead, add remaining sprouts from last cycle to dead sprouts:
    for s in sprouts.iter() {
        dead_sprouts.insert(s.pos, init_sprouts[s.tree_idx].dna_idx);
    }

    // Create a new initial sprout configuration from all dead sprouts:
    let mut dead_sprouts_by_col = HashMap::<i32, (usize, usize)>::new();
    for (pos, from_dna_idx) in dead_sprouts.iter() {
        dead_sprouts_by_col.entry(pos.x)
            // Only the topmost sprout at every position survives:
            .and_modify(|col| if col.0 < pos.y { col.0 = pos.y; col.1 = *from_dna_idx; } )
            .or_insert((pos.y, *from_dna_idx));
    }

    init_sprouts.clear();
    for (x, topmost_sprout) in dead_sprouts_by_col {
        init_sprouts.push(PlantedSprout { pos: x, dna_idx: topmost_sprout.1 });
    }

    init_sprouts.sort_by(|s1, s2| s1.pos.cmp(&s2.pos));

    let offset_shift = init_sprouts[0].pos;
    for i in 0..init_sprouts.len() {
        init_sprouts[i].pos -= offset_shift;
    }

    // All remaining sprouts have been added to dead sprouts at the end: sum up with stems
    (stems.iter().count() + dead_sprouts.iter().count()) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from(r#"    02          XX          00
01  00  XX  01  01  02  XX  02  XX"#);
        let result = solve_part1(&input);
        assert_eq!(u64::from(result), 1224);
    }

	#[test]
    fn part2_example1() {
		let input = String::from(r#"    01          XX          XX
02  00  XX  XX  01  00  02  02  XX

    02          XX          00
01  00  XX  01  01  02  XX  02  XX"#);
        let result = solve_part2(&input);
        assert_eq!(u64::from(result), 1431);
    }

	#[test]
    fn part3_example1() {
		let input = String::from(r#"    01          XX          XX
02  00  XX  XX  01  00  02  02  XX

    02          XX          00
01  00  XX  01  01  02  XX  02  XX"#);
        let result = solve_part3(&input);
        assert_eq!(u64::from(result), 4122);
    }
}
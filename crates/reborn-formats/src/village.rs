//! Village map files (plain text) shipped in `iav_data.amz`.
//!
//! Format (CRLF, whitespace-separated tokens):
//!
//! ```text
//! <x0> <y0> <x1> <y1>     map bounds (0 0 11000 11000)
//! <plot_count>
//! <plot_count> lines of: <x> <y>
//! <object_count>
//! <object_count> lines of:
//!     <entity_name> <x> <y> <a> <b> <c> <d>
//! ```
//!
//! Seen in `start.data`, `map.data`, `npc.data`, `Asset_map.data`,
//! `*village.data` (all use 7 tokens per object line).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedObject {
    pub name: String,
    /// X/Y in map units (map is 11000×11000 in shipped files).
    pub x: i32,
    pub y: i32,
    pub flags: [i32; 4],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Village {
    pub bounds: [i32; 4],
    pub plots: Vec<(i32, i32)>,
    pub objects: Vec<PlacedObject>,
}

pub fn parse_village(text: &str) -> Result<Village, String> {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.trim().is_empty())
        .collect();
    if lines.is_empty() {
        return Err("empty village file".into());
    }
    let head: Vec<i32> = lines[0]
        .split_whitespace()
        .filter_map(|t| t.parse().ok())
        .collect();
    if head.len() != 4 {
        return Err(format!("bad bounds line: {}", lines[0]));
    }
    let bounds = [head[0], head[1], head[2], head[3]];
    let mut li = 1usize;
    let next_int = |li: &mut usize| -> Result<usize, String> {
        let v = lines
            .get(*li)
            .ok_or_else(|| "unexpected end of file".to_string())?
            .trim()
            .parse::<usize>()
            .map_err(|_| format!("expected count at line {}", *li + 1))?;
        *li += 1;
        Ok(v)
    };
    let plot_count = next_int(&mut li)?;
    let mut plots = Vec::with_capacity(plot_count);
    for _ in 0..plot_count {
        let t: Vec<i32> = lines
            .get(li)
            .ok_or("truncated plot list")?
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        if t.len() < 2 {
            return Err(format!("bad plot at line {}", li + 1));
        }
        plots.push((t[0], t[1]));
        li += 1;
    }
    let object_count = next_int(&mut li)?;
    let mut objects = Vec::with_capacity(object_count);
    for _ in 0..object_count {
        let line = lines.get(li).ok_or("truncated object list")?;
        let mut it = line.split_whitespace();
        let name = it.next().ok_or("missing object name")?.to_string();
        // `start_update3.data` et `start_dino.data` se terminent par une ligne
        // `0` unique, comptée dans le nombre d'objets annoncé.
        if name == "0" && it.clone().next().is_none() {
            break;
        }
        let mut nums = [0i32; 6];
        for (i, n) in nums.iter_mut().enumerate() {
            *n = it
                .next()
                .ok_or_else(|| format!("object {} missing field {}", name, i))?
                .parse()
                .map_err(|_| format!("object {} bad field {}", name, i))?;
        }
        objects.push(PlacedObject {
            name,
            x: nums[0],
            y: nums[1],
            flags: [nums[2], nums[3], nums[4], nums[5]],
        });
        li += 1;
    }
    Ok(Village {
        bounds,
        plots,
        objects,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `start_update3.data` et `start_dino.data` finissent par une ligne `0`
    /// comptée dans le nombre d'objets annoncé : elle ferme la liste.
    #[test]
    fn ignore_la_ligne_zero_terminale() {
        let txt = "0 0 11000 11000\r\n1\r\n0 0\r\n2\r\nenv_tree_m 13 13 0 0 0 -1\r\n0\r\n";
        let v = parse_village(txt).unwrap();
        assert_eq!(v.objects.len(), 1);
        assert_eq!(v.objects[0].name, "env_tree_m");
    }

    #[test]
    fn parses_a_small_village() {
        let txt = "0 0 11000 11000\r\n1\r\n0 0\r\n2\r\nenv_tree_m 13 13 0 0 0 -1\r\nenv_road 0 9 1 2 3 4\r\n";
        let v = parse_village(txt).unwrap();
        assert_eq!(v.bounds, [0, 0, 11000, 11000]);
        assert_eq!(v.plots, vec![(0, 0)]);
        assert_eq!(v.objects.len(), 2);
        assert_eq!(v.objects[0].name, "env_tree_m");
        assert_eq!((v.objects[0].x, v.objects[0].y), (13, 13));
        assert_eq!(v.objects[0].flags, [0, 0, 0, -1]);
        assert_eq!(v.objects[1].flags, [1, 2, 3, 4]);
    }
}

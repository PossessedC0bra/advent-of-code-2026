use std::{collections::HashMap, hash::Hash, thread::current};

#[derive(Debug, Clone, Copy)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

// rvo = 6 + 5 + 2
// vor = 5 + 2 + 5

impl Waypoint {
    pub fn distance(&self, other: &Waypoint) -> i32 {
        // 0 -> 0 = 6
        // 0 -> 1 = 1
        // 0 -> 2 = 2
        // 0 -> x = x
        // 0 -> 5 = 5
        // 1 -> 0 = 5
        // 1 -> 1 = 6
        // 1 -> 2 = 1
        // 1 -> x = x - 1
        // 2 -> 0 = 4
        // 2 -> 1 = 5
        // 2 -> 2 = 6
        // 2 -> 3 = 1
        // 2 -> x = x - 2
        // y -> x = 6 - (x - y)

        // x -> y = if x < y then y - x else 6 + (y - x)
        // 4 -> 1 = 3
        // 5 -> 1 = 2
        (((6 + (*other as i32 - *self as i32)) - 1) % 6) + 1
    }

    pub fn parse(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }
}

struct Waypoints {
    current_index: usize,
}

impl Waypoints {
    const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    pub fn new() -> Self {
        Self { current_index: 0 }
    }

    fn current(&self) -> char {
        Self::WAYPOINTS[self.current_index]
    }

    fn next(&mut self) -> char {
        self.current_index = (self.current_index + 1) % Self::WAYPOINTS.len();
        self.current()
    }

    pub fn go_to(&mut self, waypoint: char) -> i32 {
        let mut distance = 1;
        while self.next() != waypoint {
            distance += 1;
        }
        distance
    }
}

pub(crate) fn part_1(input: &str) -> i32 {
    // let mut waypoints = Waypoints::new();
    // input.chars().map(|c| waypoints.go_to(c)).sum()

    input
        .chars()
        .fold(
            (Waypoint::Red, 0),
            |(current_waypoint, distance), next_waypoint| {
                if let Some(next) = Waypoint::parse(next_waypoint) {
                    (next, distance + current_waypoint.distance(&next))
                } else {
                    (current_waypoint, distance)
                }
            },
        )
        .1
}

pub(crate) fn part_2(input: &str) -> i32 {
    let mut frequencies = input.chars().fold(HashMap::new(), |mut acc, waypoint| {
        let entry = acc.entry(waypoint).or_insert(0);
        *entry += 1;
        acc
    });

    let mut current_position = Waypoint::Red;
    let mut total_distance = 0;
    while !frequencies.is_empty() {
        let (max_pos, max_dist) = {
            frequencies
                .iter()
                .fold(None, |acc, (c, _)| {
                    if let Some(new_waypoint) = Waypoint::parse(c.to_owned()) {
                        return match acc {
                            None => Some((c.to_owned(), current_position.distance(&new_waypoint))),
                            Some((max_pos, max_dist)) => {
                                if current_position.distance(&new_waypoint) > max_dist {
                                    Some((c.to_owned(), current_position.distance(&new_waypoint)))
                                } else {
                                    Some((max_pos, max_dist))
                                }
                            }
                        };
                    }

                    acc
                })
                .unwrap()
        };

        let freq = &mut frequencies;
        let count = (*freq).remove(&max_pos).unwrap();
        total_distance += max_dist;
        total_distance += (count - 1) * 6;

        current_position = Waypoint::parse(max_pos.to_owned()).unwrap();
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_eq;

    #[test]
    fn test_waypoint_distance() {
        assert_eq!(Waypoint::Red.distance(&Waypoint::Red), 6);
        assert_eq!(Waypoint::Red.distance(&Waypoint::Orange), 1);
        assert_eq!(Waypoint::Orange.distance(&Waypoint::Red), 5);
        assert_eq!(Waypoint::Violet.distance(&Waypoint::Red), 1);
        assert_eq!(Waypoint::Blue.distance(&Waypoint::Orange), 3);
    }

    #[test]
    fn test_program_1() {
        let program = "roygbv";
        assert_eq!(part_1(program), 11);
    }

    #[test]
    fn test_program_2() {
        let program = "vbgyor";
        assert_eq!(part_1(program), 30);
    }

    #[test]
    fn test_program_3() {
        let program = "vvvvvv";
        assert_eq!(part_1(program), 35);
    }

    #[test]
    fn test_part_1() {
        let program = "byvryoororyvbvrryrroyoovrrvvorroybryrvorbobyooyyrorvyvvovoboroyoyoyovobovorvyrorbovryvvoryrvyoorvroooyyvyyyrvobbovoyorrroobryovoborvrvyrororbvoryrvyyrrrbborovryvovbyoyryoyyyrobbovrbbyrrvovrooorvoooorovboorbrvbroorvyrbbyoyyyrrbvyyyryvyrovrbrbryrobbvbroovovvyoyyryyvbryvybororooryooyorrrorvyovooyyyryvobrrvyrvvoovoyvobobyvvybryrooryorbvryborbvbooorrrbyobovrroyoovroborrvbyyybbrobbrrvroovvoovororrbbbyoyyobobyryrbryryorvbvorvrvoybrryoorrryrvoooyyoyvrobroyoyvbyyryoryvobyobbyobvvybrrbrvvvorvyrrbyvoorbyyoroorvbyovooorrryborryboorbybybyrbobrorroyrryooyooyborrbbobooroyboroybvrorororrvrrrbooooyobryyvvoroovyboyrrbyyoyvyooborovrrvboobovryovovbrvororoobobbryorrybboborryyoryryrvrryoyobryrybbrobryryrrovyyryvvoorboroyrroyboovovorryrybboybooyboobboyrrrrooyrorvyrrvyrvvoooovrvrrbrobbryoyrrrvvorryorrrrvorbyyoobrrvrboobvoyoyrbooryrbvbrobvoyyyovyoorvvvyovroobryorvbborvyoyrryyorrvoboyooyobvbryorryrvbyororryrvyyobvrroroorroovryryvbyvroyyyvoyoyryoryoyrbrvryyvboyyorvrrovorryovbryoobboyryrrbvrbybbbooobbvobbrvyyovry";
        assert_eq!(part_1(program), 3686)
    }

    #[test]
    fn test_part_2() {
        let program = "byvryoororyvbvrryrroyoovrrvvorroybryrvorbobyooyyrorvyvvovoboroyoyoyovobovorvyrorbovryvvoryrvyoorvroooyyvyyyrvobbovoyorrroobryovoborvrvyrororbvoryrvyyrrrbborovryvovbyoyryoyyyrobbovrbbyrrvovrooorvoooorovboorbrvbroorvyrbbyoyyyrrbvyyyryvyrovrbrbryrobbvbroovovvyoyyryyvbryvybororooryooyorrrorvyovooyyyryvobrrvyrvvoovoyvobobyvvybryrooryorbvryborbvbooorrrbyobovrroyoovroborrvbyyybbrobbrrvroovvoovororrbbbyoyyobobyryrbryryorvbvorvrvoybrryoorrryrvoooyyoyvrobroyoyvbyyryoryvobyobbyobvvybrrbrvvvorvyrrbyvoorbyyoroorvbyovooorrryborryboorbybybyrbobrorroyrryooyooyborrbbobooroyboroybvrorororrvrrrbooooyobryyvvoroovyboyrrbyyoyvyooborovrrvboobovryovovbrvororoobobbryorrybboborryyoryryrvrryoyobryrybbrobryryrrovyyryvvoorboroyrroyboovovorryrybboybooyboobboyrrrrooyrorvyrrvyrvvoooovrvrrbrobbryoyrrrvvorryorrrrvorbyyoobrrvrboobvoyoyrbooryrbvbrobvoyyyovyoorvvvyovroobryorvbborvyoyrryyorrvoboyooyobvbryorryrvbyororryrvyyobvrroroorroovryryvbyvroyyyvoyoyryoryoyrbrvryyvboyyorvrrovorryovbryoobboyryrrbvrbybbbooobbvobbrvyyovry";
        assert_eq!(part_2(program), 3686)
    }
}

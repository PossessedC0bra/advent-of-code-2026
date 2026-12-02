use std::{collections::HashMap, hash::Hash};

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
    let mut waypoints = Waypoints::new();
    input.chars().map(|c| waypoints.go_to(c)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_eq;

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
}

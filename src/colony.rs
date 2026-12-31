use crate::canvas::{Canvas, Rgb};

const WIDTH: usize = 7;
const N: usize = WIDTH * 3;
const START: u64 = 12470;

#[derive(Clone, Copy)]
struct Agent {
    strategy: u8,
    last: bool,
    stock: u8,
}

pub struct Colony {
    agents: [Agent; N],
    round: u64,
}

impl Default for Colony {
    fn default() -> Self {
        Self {
            agents: std::array::from_fn(|i| Agent {
                strategy: (i % 3) as u8,
                last: true,
                stock: 5,
            }),
            round: 0,
        }
    }
}

impl Colony {
    pub fn visible(ms: u64) -> bool {
        // Explicit scene ownership: only visible during SIMULATION birth, ecology/taxonomy,
        // incursion stress, enduring late survival, and final surviving remnant.
        (12470..14780).contains(&ms)
            || (73530..88340).contains(&ms)
            || (133900..147520).contains(&ms)
            || (176960..205560).contains(&ms)
    }
    fn step(&mut self) {
        let previous = self.agents;
        let shock = [146400, 169610, 193460].iter().any(|ms| {
            (ms - START) / 340 == self.round
        });
        let horizontal = self.round % 4 < 2;
        let parity = self.round as usize % 2;
        for i in 0..N {
            let x = i % WIDTH;
            let y = i / WIDTH;
            let j = if horizontal {
                y * WIDTH + (x + if x % 2 == parity {1} else {WIDTH-1}) % WIDTH
            } else {
                ((y + if y % 2 == parity {1} else {2}) % 3) * WIDTH + x
            };
            let a = previous[i];
            let b = previous[j];
            let choose = |agent: Agent, opponent: Agent| match agent.strategy {
                0 => true,
                1 => false,
                _ => opponent.last,
            };
            let cooperate = choose(a,b);
            let payoff = match (cooperate,choose(b,a)) {
                (true,true) => 4,
                (false,true) => 5,
                (true,false) => 0,
                (false,false) => 1,
            };
            let stock = a.stock.saturating_add(payoff).saturating_sub(2).min(18);
            let adopt = stock <= 1 && b.stock >= 3;
            self.agents[i] = Agent {
                strategy: if adopt {b.strategy} else {a.strategy},
                last: cooperate,
                stock: if shock {stock/3} else if adopt {4} else {stock},
            };
        }
        self.round += 1;
    }

    pub fn draw(&mut self, c: &mut Canvas, ms: u64, pane: usize) {
        if !Self::visible(ms) || c.rows < 25 || c.cols < pane+22 { return; }
        let target = 1+(ms-START)/340;
        if target < self.round { *self=Self::default(); }
        while self.round < target {self.step();}
        let x = if ms < 14780 {pane+3} else {c.cols-17};
        let y = c.rows-7;
        let surviving = ms >= 193460;
        for (i,a) in self.agents.iter().enumerate() {
            // Never stamp dead stock==0 agents as permanent static corner dots.
            if a.stock == 0 {continue;}
            if surviving && a.stock < 5 {continue;}
            let px=x+2*(i%WIDTH);
            let py=y+i/WIDTH;
            if px>=c.cols || py>=c.rows-2 {continue;}
            if !c.vacant(py*c.cols+px) && ms < 14780 {continue;}
            let col=if a.last {Rgb::CYAN} else {Rgb::GOLD};
            let ch=match a.stock {1..=5=>'o',6..=11=>'O',_=>'✦'};
            c.put_char(px,py,ch,col.scale(0.54+a.stock as f32/40.),None,false);
            if a.last && i%WIDTH < WIDTH-1 && self.agents[i+1].last && self.agents[i+1].stock > 0
                && c.vacant(py*c.cols+px+1) {
                c.put_char(px+1,py,'─',Rgb::CYAN.scale(0.38),None,false);
            }
        }
    }
}

#[test]
fn colony_never_leaves_dead_corner_dots() {
    let mut colony = Colony::default();
    let mut c = Canvas::new(124, 36);
    // Unrelated scenes must emit zero colony cells.
    for ms in [20_000, 35_000, 50_000, 65_000, 114_000, 152_000, 161_200, 170_000] {
        c.clear(Rgb::BLACK);
        assert!(!Colony::visible(ms));
        colony.draw(&mut c, ms, 48);
        assert!((0..124*36).all(|i| c.pixel(i).0 == ' '), "unexpected colony cell at {ms}ms");
    }
    // Owned scenes must never stamp dead '·' dots.
    for ms in [13_500, 80_000, 140_000, 185_000, 200_000] {
        c.clear(Rgb::BLACK);
        assert!(Colony::visible(ms));
        colony.draw(&mut c, ms, 48);
        let dead = (0..124*36).filter(|&i| c.pixel(i).0 == '·').count();
        assert_eq!(dead, 0, "dead dot found at {ms}ms");
    }
    // At least some agents must remain alive through the middle ecology scene.
    colony.draw(&mut c, 80_000, 48);
    assert!(colony.agents.iter().any(|a| a.stock > 0));
}

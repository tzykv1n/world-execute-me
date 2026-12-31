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
                (true,true) => 3,
                (false,true) => 5,
                (true,false) => 0,
                (false,false) => 1,
            };
            let stock = a.stock.saturating_add(payoff).saturating_sub(2).min(18);
            let adopt = stock == 0 && b.stock > 5;
            self.agents[i] = Agent {
                strategy: if adopt {b.strategy} else {a.strategy},
                last: cooperate,
                stock: if shock {stock/4} else if adopt {3} else {stock},
            };
        }
        self.round += 1;
    }

    pub fn draw(&mut self, c: &mut Canvas, ms: u64, pane: usize) {
        if ms < START || c.rows < 25 || c.cols < pane+22 { return; }
        let target = 1+(ms-START)/340;
        if target < self.round { *self=Self::default(); }
        while self.round < target {self.step();}
        let x = if ms < 14780 {pane+3} else {c.cols-17};
        let y = c.rows-7;
        let surviving = ms >= 193460;
        for (i,a) in self.agents.iter().enumerate() {
            let px=x+2*(i%WIDTH);
            let py=y+i/WIDTH;
            if !c.vacant(py*c.cols+px) && ms < 14780 {continue;}
            if surviving && a.stock < 7 {continue;}
            let col=if a.last {Rgb::CYAN} else {Rgb::GOLD};
            let ch=match a.stock {0=>'·',1..=5=>'o',6..=11=>'O',_=>'✦'};
            c.put_char(px,py,ch,col.scale(0.54+a.stock as f32/40.),None,false);
            if a.last && i%WIDTH < WIDTH-1 && self.agents[i+1].last
                && c.vacant(py*c.cols+px+1) {
                c.put_char(px+1,py,'─',Rgb::CYAN.scale(0.38),None,false);
            }
        }
    }
}

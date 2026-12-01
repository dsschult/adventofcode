use std::fs::read_to_string;
use std::collections::HashMap;
use std::collections::VecDeque;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename) 
        .unwrap()  // panic on possible file-reading errors
        .lines()  // split the string into an iterator of string slices
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum Pulse {
    High,
    Low,
}

struct BroadcastModule<'a> {
    outputs: Vec<&'a str>
}

struct FlipFlopModule<'a> {
    outputs: Vec<&'a str>,
    state: bool,
}

impl FlipFlopModule<'_> {
    fn flipflop(&mut self) -> Pulse {
        let output = match self.state {
            false => Pulse::High,
            true => Pulse::Low,
        };
        // invert state
        self.state = !self.state;
        output
    }
}

struct ConjunctionModule<'a> {
    outputs: Vec<&'a str>,
    inputs: HashMap<&'a str, Pulse>,
}

impl<'a> ConjunctionModule<'a> {
    fn get_pulse(&mut self, name: &'a str, pulse: Pulse) -> Pulse {
        self.inputs.insert(&name, pulse);
        //println!("conjunction inputs: {:?}", self.inputs);
        if self.inputs.values().all(|x| *x == Pulse::High) {
            Pulse::Low
        } else {
            Pulse::High
        }
    }
}

enum Module<'a> {
    Broadcast(BroadcastModule<'a>), // output modules
    FlipFlop(FlipFlopModule<'a>), // output modules, on/off state
    Conjunction(ConjunctionModule<'a>), // output modules, input states
    Other,
}

impl<'a> Module<'a> {
    fn from(line: &str) -> (&str, Module) {
        let mut iter = line.split("->").map(|x| x.trim());
        let name = iter.next().unwrap();
        let outputs = iter.next().unwrap().split(',').map(|x| x.trim()).collect::<Vec<_>>();
        match name.chars().next() {
            Some('%') => (name.strip_prefix('%').unwrap(), Module::FlipFlop(FlipFlopModule{outputs: outputs, state: false})),
            Some('&') => (name.strip_prefix('&').unwrap(), Module::Conjunction(ConjunctionModule{outputs: outputs, inputs: HashMap::new()})),
            Some(_) => (name, if name == "broadcaster" { Module::Broadcast(BroadcastModule{outputs: outputs}) } else { Module::Other }),
            None => panic!("unknown Module"),
        }
    }

    fn process_input<'b>(&'b mut self, pulse: Pulse, in_name: &'a str) -> (Pulse, Option<&'b Vec<&'a str>>) {
        // take an input pulse and module name, and return a pulse and Vec of modules
        let mut outputs = None;
        let p = match self {
            Module::Broadcast(m) => {
                outputs = Some(&m.outputs);
                pulse
            },
            Module::FlipFlop(m) => match pulse {
                Pulse::High => pulse, // outputs is None, so nothing happens
                Pulse::Low => {
                    let p = m.flipflop();
                    outputs = Some(&m.outputs);
                    p
                }
            },
            Module::Conjunction(m) => {
                let p = m.get_pulse(in_name, pulse);
                outputs = Some(&m.outputs);
                p
            },
            Module::Other => pulse, // outputs is None, so nothing happens
        };
        (p, outputs)
    }

    fn get_outputs(&self) -> Option<&'a Vec<&str>> {
        // get the list of outputs
        match self {
            Module::Broadcast(m) => Some(&m.outputs),
            Module::FlipFlop(m) => Some(&m.outputs),
            Module::Conjunction(m) => Some(&m.outputs),
            _ => None,
        }
    }
}

struct Modules<'a> {
    mods: HashMap<&'a str, Module<'a>>,
    total_low: u64,
    total_high: u64,
}

impl<'a> Modules<'a> {
    fn new(lines: &Vec<String>) -> Modules {
        let mut m: HashMap<&str, Module> = HashMap::new();
        let mut cm = Vec::new();
        for line in lines {
            let (name, module) = Module::from(line);
            if let Module::Conjunction(_) = module {
                cm.push(name);
            }
            m.insert(name, module);
        }

        // go through all module outputs and set conjunction inputs
        for name in cm {
            let mut inputs = HashMap::new();
            for (name2, module2) in m.iter_mut() {
                match module2.get_outputs() {
                    None => {},
                    Some(o) => if o.iter().any(|n| n == &name) {
                        inputs.insert(*name2, Pulse::Low);
                    }
                }
            }
            if let Module::Conjunction(ref mut c) = m.get_mut(name).unwrap() {
                println!("creating conjunction inputs {} = {:?}", name, inputs);
                c.inputs = inputs;
            }
        }

        Modules{ mods: m, total_high: 0, total_low: 0 }
    }

    fn button(&mut self) -> (u64, u64) {
        //println!("button -Low-> broadcaster");
        let mut rx_low = 0;
        let mut rx_high = 0;
        let mut orders = VecDeque::from([("button", "broadcaster", Pulse::Low)]);
        while !orders.is_empty() {
            let (input_name, name, pulse) = orders.pop_front().unwrap();
            match pulse {
                Pulse::High => {
                    self.total_high += 1;
                    if name == "rx" {
                        rx_high += 1;
                    }
                },
                Pulse::Low => {
                    self.total_low += 1;
                    if name == "rx" {
                        rx_low += 1;
                    }
                },
            };
            match self.mods.get_mut(name) {
                None => { },
                Some(m) => match m.process_input(pulse, input_name) {
                    (_, None) => { },
                    (p, Some(outputs)) => {
                        for out in outputs.into_iter() {
                            orders.push_back((name, out, p.clone()));
                            //println!("{} -{:?}-> {}", name, p, out);
                        }
                    }
                }
            };
        }
        (rx_low,rx_high)
    }
}


fn main() {
    let lines = read_lines("input");
    let mut m = Modules::new(&lines);
    for i in 0..100000000000 as u64 {
        match m.button() {
            (1,x) => {
                println!("Single low pulse to rx: {}", i);
                println!("High pulse to rx: {}", x);
                break;
            }
            _x => {
                //println!("button press: {:?}", _x);
            }
        }
    }
    println!("total pulse mult: {}", m.total_low*m.total_high);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        let sample: Vec<String> = "broadcaster -> a, b, c
%a -> b
%b -> c
%c -> inv
&inv -> a
".lines().map(String::from).collect();

        let mut m = Modules::new(&sample);
        m.button();
        assert_eq!(m.total_low, 8);
        assert_eq!(m.total_high, 4);
        for _ in 0..999 {
            m.button();
        }
        assert_eq!(m.total_low, 8000);
        assert_eq!(m.total_high, 4000);
        
        assert_eq!(m.total_low*m.total_high, 32000000);
    }

    #[test]
    fn test_advanced() {
        let sample: Vec<String> = "broadcaster -> a
%a -> inv, con
&inv -> b
%b -> con
&con -> output
".lines().map(String::from).collect();

        let mut m = Modules::new(&sample);
        m.button();
        assert_eq!(m.total_low, 4);
        assert_eq!(m.total_high, 4);
        m.button();
        assert_eq!(m.total_low, 8);
        assert_eq!(m.total_high, 6);
        m.button();
        assert_eq!(m.total_low, 13);
        assert_eq!(m.total_high, 9);
        m.button();
        assert_eq!(m.total_low, 17);
        assert_eq!(m.total_high, 11);

        for _ in 0..996 {
            m.button();
        }
        assert_eq!(m.total_low, 4250);
        assert_eq!(m.total_high, 2750);
        
        assert_eq!(m.total_low*m.total_high, 11687500);
    }
}
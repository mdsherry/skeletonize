use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, HashSet},
    fmt::Write,
    ops::{BitAnd, BitOr},
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lift(u64);
impl std::fmt::Debug for Lift {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Lift(")?;
        let mut first = true;
        for i in 0..self.0.ilog2() + 1 {
            if (1 << i) & self.0 != 0 {
                if first {
                    first = false;
                } else {
                    f.write_char(',')?;
                }
                (i + 1).fmt(f)?
            }
        }
        f.write_str(")")
    }
}

impl Lift {
    pub fn new(value: u64) -> Self {
        Lift(value)
    }

    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

impl BitAnd for Lift {
    type Output = Lift;

    fn bitand(self, rhs: Self) -> Self::Output {
        Lift(self.0 & rhs.0)
    }
}

impl BitOr for Lift {
    type Output = Lift;

    fn bitor(self, rhs: Self) -> Self::Output {
        Lift(self.0 | rhs.0)
    }
}

fn make_bricks(treadles: &[Lift]) -> Vec<Lift> {
    let mut rv = treadles.to_vec();
    let mut i = 0;
    let mut seen = BTreeSet::new();
    for lift in treadles {
        seen.insert(*lift);
    }
    while i < rv.len() {
        let chosen = rv[i];
        let l = rv.len();
        for j in (i + 1)..l {
            let intersection = chosen & rv[j];
            if intersection.0 != 0 && seen.insert(intersection) {
                rv.push(intersection);
            }
        }
        i += 1;
    }

    rv
}

type TargetOptions = Vec<(Lift, Lift)>;

fn make_target_options(targets: &[Lift], bricks: &[Lift]) -> Vec<TargetOptions> {
    let mut rv: Vec<TargetOptions> = vec![];
    let mut used: BTreeMap<Lift, usize> = BTreeMap::new();
    for &target in targets {
        let mut compositions = vec![];
        for i in 0..(bricks.len() - 1) {
            let lbrick = bricks[i];
            if lbrick == target {
                continue;
            }
            if (lbrick & target) != lbrick {
                continue;
            }
            for &rbrick in &bricks[i + 1..] {
                if lbrick | rbrick == target
                    && lbrick & rbrick != lbrick
                    && lbrick & rbrick != rbrick
                {
                    compositions.push((lbrick, rbrick));
                    *used.entry(lbrick).or_default() += 1;
                    *used.entry(rbrick).or_default() += 1;
                }
            }
        }
        compositions.push((target, target));
        *used.entry(target).or_default() += 1;
        rv.push(compositions);
    }
    rv.sort_unstable_by_key(|composistions| composistions.len());
    for compositions in &mut rv {
        compositions.sort_unstable_by_key(|(l, r)| Reverse(used[l] + used[r]));
        compositions.sort_by_key(|(l, r)| !(l == r || (*l & *r).0 == 0));
    }

    rv
}

#[derive(Debug, Clone)]
pub struct Reducer {
    options: Vec<TargetOptions>,
    target_count: usize,
    selected: Vec<Lift>,
    option_depth: usize,
    selected_len: usize,
    checking_option: usize,
    selected_stack: Vec<usize>,
    checking_stack: Vec<usize>,
}

impl Reducer {
    pub fn new(treadles: &[Lift], target_count: usize) -> Self {
        // Remove duplicates and empty treadlings
        let mut distinct_treadles = treadles.iter().copied().collect::<HashSet<_>>();
        let treadles: Vec<_> = treadles
            .iter()
            .copied()
            .filter(|t| !t.is_empty() && distinct_treadles.remove(t))
            .collect();

        let bricks = make_bricks(&treadles);

        let options = make_target_options(&treadles, &bricks);

        Reducer {
            options,
            target_count,
            selected: Vec::with_capacity(target_count + 1),
            option_depth: 0,
            selected_len: 0,
            checking_option: 0,
            selected_stack: Vec::with_capacity(treadles.len()),
            checking_stack: Vec::with_capacity(treadles.len()),
        }
    }

    fn push(&mut self) {
        self.option_depth += 1;
        self.selected_stack.push(self.selected_len);
        self.selected_len = self.selected.len();
        self.checking_stack.push(self.checking_option);
        self.checking_option = 0;
    }

    fn pop(&mut self) {
        assert_ne!(self.option_depth, 0);
        self.selected_len = self
            .selected_stack
            .pop()
            .expect("Checked whether we're empty");
        self.checking_option = self.checking_stack.pop().expect("Should also be non-empty");
        self.option_depth -= 1;

        assert_eq!(self.option_depth, self.selected_stack.len());
        assert_eq!(self.option_depth, self.checking_stack.len());
    }
}

impl Iterator for Reducer {
    type Item = Vec<Lift>;

    fn next(&mut self) -> Option<Self::Item> {
        'outmost: loop {
            self.selected.truncate(self.selected_len);

            assert_eq!(self.option_depth, self.selected_stack.len());
            assert_eq!(self.option_depth, self.checking_stack.len());
            if self.options.len() <= self.option_depth {
                self.pop();
                if self.selected.len() <= self.target_count {
                    return Some(self.selected.clone());
                } else {
                    continue 'outmost;
                }
            }

            let option = &self.options[self.option_depth];
            if self.checking_option >= option.len() {
                // We've exhausted this option. Pop the stacks.
                assert_eq!(self.option_depth, self.selected_stack.len());
                assert_eq!(self.option_depth, self.checking_stack.len());

                if self.selected_stack.is_empty() {
                    assert_eq!(0, self.option_depth);
                    assert!(self.checking_stack.is_empty());
                    return None;
                } else {
                    self.pop();
                    continue 'outmost;
                }
            }

            if option
                .iter()
                .any(|(l, r)| self.selected.contains(l) && self.selected.contains(r))
            {
                // Ensure that if this fails, we skip a further step up the stack
                self.checking_option = option.len();
                self.push();
                continue 'outmost;
            }

            let (l, r) = option[self.checking_option];
            self.checking_option += 1;
            if !self.selected.contains(&l) {
                self.selected.push(l);
            }
            if !self.selected.contains(&r) {
                self.selected.push(r);
            }
            if self.selected.len() > self.target_count {
                continue;
            }
            self.push();
        }
    }
}

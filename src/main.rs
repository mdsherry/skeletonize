use skeletonize::{Lift, Reducer};

fn main() {
    // let treadles = [
    //     Lift::new(0b1011000),
    //     Lift::new(0b0111000),
    //     Lift::new(0b1001100),
    //     Lift::new(0b0101100),
    //     Lift::new(0b1000100),
    //     Lift::new(0b1100000),
    //     Lift::new(0b0011111),
    //     Lift::new(0b0100110),
    //     Lift::new(0b1000010),
    //     Lift::new(0b0100010),
    //     Lift::new(0b1000001),
    //     Lift::new(0b0100001),
    // ];
    let treadles = [
        Lift::new(0b001010),
        Lift::new(0b101101),
        Lift::new(0b111100),
        Lift::new(0b111010),
        Lift::new(0b110110),
        Lift::new(0b001110),
    ];

    let answer = Reducer::new(&treadles, 5).next().unwrap();
    'outer: for treadle in treadles {
        for i in 0..answer.len() {
            let l = answer[i];
            if (l & treadle).is_empty() {
                continue;
            }
            if l == treadle {
                println!("{treadle:?} = {l:?}");
                continue 'outer;
            }
            for r in &answer[i + 1..] {
                if l | *r == treadle {
                    println!("{treadle:?} = {l:?} + {r:?}");
                    continue 'outer;
                }
            }
        }
    }

    println!("Total solutions: {}", Reducer::new(&treadles, 5).count());
}

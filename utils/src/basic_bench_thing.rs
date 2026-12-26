//! [`BasicBenchThing`].

use clap::Parser;

use crate::*;

/// A basic benchmarker thing.
#[derive(Debug, Clone, Copy, Parser)]
pub struct BasicBenchThing {
    /** The number of parsings to do for each subdatapoint.  */ #[arg(long, default_value_t = 1000)] pub num         : u32 ,
    /** The number of most recent subdatapoints to evaluate. */ #[arg(long, default_value_t = 8   )] pub window      : u32 ,
    /** The max % by which subdatapoints can differ.         */ #[arg(long, default_value_t = 0.05)] pub tolerance   : f64 ,
    /** Move dropping the produced values to after timing.   */ #[arg(long                        )] pub exclude_drop: bool,
}

impl BasicBenchThing {
    /// [`Self::bench_with_input`] with a value of `()`.
    pub fn bench<F: FnMut() -> T, T>(self, mut f: F) -> MyDuration {
        self.bench_with_input(|()| f(), ())
    }

    /// Make a [`Vec`] with [`Self::num`] [`Clone`]s of `input`, time how long it takes to call `f` all of them, and repeat until the past [`Self::window`] runs are all within [`Self::tolerance`]% of each other.
    pub fn bench_with_input<F: FnMut(T) -> U, T: Clone, U>(self, mut f: F, input: T) -> MyDuration {
        let mut times = Vec::with_capacity(self.window as usize);

        loop {
            let inputs = vec![input.clone(); self.num as usize];
            let mut outs = Vec::with_capacity(self.num as usize);

            let timer = MyInstant::now();

            match self.exclude_drop {
                true  => for input in inputs {outs.push(std::hint::black_box(f(input)));},
                false => for input in inputs {let _ =   std::hint::black_box(f(input)) ;},
            }

            times.push(timer.elapsed());

            if times.len() == self.window as usize {
                if times.iter().all(|&a| times.iter().all(|&b| ((a / b) - 1.0).abs() < self.tolerance)) {
                    return times.into_iter().sum::<MyDuration>() / self.window / self.num;
                } else {
                    times.remove(0);
                }
            }
        }
    }
}

//! Get stats about benchmarks.

use crate::prelude::*;

/// Get stats about benchmarks.
#[derive(Debug, Parser, Default)]
pub struct Args {
    /// The title of the benchmark.
    #[arg(long)]
    pub title: String,
    /// The things being benchmarked.
    #[arg(long, num_args = 0..)]
    pub columns: Vec<String>,
    /// How many benchmarks to wait before showing the current stats.
    #[arg(long, default_value = "100")]
    pub prog_every: u32,
    /// Print the table as markdown.
    #[arg(long)]
    pub markdown: bool,
    /// Don't print the factor row.
    #[arg(long)]
    pub no_factor: bool,
}

/// The state.
#[derive(Debug)]
struct State {
    /** The title.                                              */ title     : String,
    /** The names of the columns.                               */ columns   : Vec<String>,
    /** The number of lines after which to print progress info. */ prog_every: u32,
    /** The number of benchmarks.                               */ count     : u32,
    /** The current sum of each thing's times.                  */ sums      : Vec<MyDuration>,
    /** The current min of each thing's times.                  */ mins      : Vec<MyDuration>,
    /** The current max of each thing's times.                  */ maxs      : Vec<MyDuration>,
    /** The number of lines to replace on next print.           */ out_lines : u64,
    /** The time at which this process started.                 */ start     : MyInstant,
    /** If the table should be printed as markdown.             */ markdown  : bool,
    /** If the factor row should be printed.                    */ factor    : bool,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        let mut state = State {
            title     : self.title,
            columns   : self.columns,
            prog_every: self.prog_every,
            count     : 0,
            sums      : Vec::new(),
            mins      : Vec::new(),
            maxs      : Vec::new(),
            out_lines : 0,
            start     : MyInstant::now(),
            markdown  : self.markdown,
            factor    : !self.no_factor,
        };

        for line in std::io::stdin().lines().map(Result::unwrap) {
            state.process_line(&line);
        }

        state.print_table(false);
    }
}

impl State {
    /// Process a line.
    fn process_line(&mut self, line: &str) {
        self.count += 1;

        for (i, time) in line.split('\t').map(|s| s.parse().expect(s)).enumerate() {
            if i >= self.sums.len() {
                self.sums.push(Default::default());
                self.mins.push(time);
                self.maxs.push(time);
            }

            self.sums[i] += time;
            self.mins[i] = self.mins[i].min(time);
            self.maxs[i] = self.maxs[i].max(time);
        }

        if self.count.is_multiple_of(self.prog_every) {
            self.print_table(true);
        }
    }

    /// Print the data as a table.
    fn print_table(&mut self, temp: bool) {
        if self.markdown {
            self.print_markdown_table()
        } else {
            self.print_raw_table()
        }

        if temp {
            println!("Entries: {}"   , self.count          );
            println!("Elapsed: {:.3}", self.start.elapsed());
            self.out_lines += 2;
        }
    }

    /// Make the table.
    fn make_table(&mut self) -> Vec<Vec<String>> {
        let mut ret = Vec::new();

        let mut row = vec![self.title.clone()]; for column in &self.columns { row.push(column.clone());                     } ret.push(row);
        let mut row = vec!["Sum" .into()     ]; for &sum   in &self.sums    { row.push(format!("{sum:.3}"               )); } ret.push(row);
        let mut row = vec!["Min" .into()     ]; for &min   in &self.mins    { row.push(format!("{min:.3}"               )); } ret.push(row);
        let mut row = vec!["Max" .into()     ]; for &max   in &self.maxs    { row.push(format!("{max:.3}"               )); } ret.push(row);
        let mut row = vec!["Mean".into()     ]; for &sum   in &self.sums    { row.push(format!("{:.3}", sum / self.count)); } ret.push(row);

        if self.factor && let Some(&base) = self.sums.first() {
            let mut row = vec!["Factor".into()];

            for &sum in &self.sums {
                row.push(format!("{:.3}", sum / base));
            }

            ret.push(row);
        }

        ret
    }

    /// Print the table as TSV.
    fn print_raw_table(&mut self) {
        for _ in 0..self.out_lines {
            print!("\x1b[1A\x1b[K");
        }

        self.out_lines = 0;

        let table = self.make_table();

        for row in table {
            for (i, cell) in row.into_iter().enumerate() {
                match i {
                    0 => print!("{cell}"),
                    _ => print!("\t{cell}"),
                }
            }

            println!();
            self.out_lines += 1;
        }
    }

    /// Print the table as markdown.
    fn print_markdown_table(&mut self) {
        for _ in 0..self.out_lines {
            print!("\x1b[1A\x1b[K");
        }

        self.out_lines = 0;

        let table = self.make_table();

        let mut widths = Vec::<usize>::new();

        for row in table.iter() {
            for (i, cell) in row.iter().enumerate() {
                if let Some(width) = widths.get_mut(i) {
                    *width = (*width).max(cell.chars().count() + 1);
                } else {
                    widths.push(cell.chars().count() + 1);
                }
            }
        }

        let (header, rows) = table.split_first().unwrap();

        print!("|");
        for (i, (cell, &width)) in header.iter().zip(&widths).enumerate() {
            match i {
                0 => print!("{cell:<width$}|"),
                _ => print!("{cell:>width$}|"),
            }
        }
        println!();

        self.out_lines += 1;

        print!("|");
        for (i, &width) in widths.iter().enumerate() {
            match i {
                0 => print!("{:-<width$}|", ":"),
                _ => print!("{:->width$}|", ":"),
            }
        }
        println!();

        self.out_lines += 1;

        for row in rows {
            print!("|");
            for (i, (cell, &width)) in row.iter().zip(&widths).enumerate() {
                match i {
                    0 => print!("{cell:<width$}|"),
                    _ => print!("{cell:>width$}|"),
                }
            }
            println!();

            self.out_lines += 1;
        }
    }
}

# Better URL Bench

A basic benchmarker for [Better URL](../better-url), including comparing it with Servo's URL crate and Ada's URL crate.

Licensed under the Affero General Public License V3 or later.

https://www.gnu.org/licenses/agpl-3.0.html



# Findings

Please note that this is comparing against Servo's URL crate (`url`) at version 2.5.8 and Ada's URL crate (`ada-url`) at version 4.0.0.

Presumably future versions of those crates will have optimizations that make the below numbers wrong.

## Parsing URLs

- These are done on the same computer as [../benchmarks.md](../benchmarks.md).

- The top100 and wikipedia tables use [Ada's Various URL Datasets](https://github.com/ada-url/url-various-datasets).

- The reddit table uses [Smythp's reddit links dataset](https://github.com/smythp/reddit_links_dataset).

|top100  |    BURL|   Servo|  Servo+|     Ada|    Ada+|
|:-------|-------:|-------:|-------:|-------:|-------:|
|Sum     | 15.90ms| 53.77ms| 58.17ms| 20.55ms| 25.88ms|
|Min     |  9.71ns| 19.40ns| 18.45ns| 47.09ns| 47.51ns|
|Max     |  1.03µs|  5.75µs|  5.80µs|  2.77µs|  2.83µs|
|Mean    |158.91ns|537.50ns|581.55ns|205.41ns|258.72ns|
|Factor  |   1.000|   3.383|   3.660|   1.293|   1.628|

|wikipedia_100k|    BURL|   Servo|  Servo+|     Ada|    Ada+|
|:-------------|-------:|-------:|-------:|-------:|-------:|
|Sum           | 13.94ms| 40.91ms| 45.92ms| 16.35ms| 21.70ms|
|Min           | 14.73ns| 25.37ns| 27.24ns| 59.58ns| 58.79ns|
|Max           |689.89ns|  3.04µs|  3.08µs|613.24ns|820.63ns|
|Mean          |139.43ns|409.07ns|459.16ns|163.50ns|216.98ns|
|Factor        |   1.000|   2.934|   3.293|   1.173|   1.556|

|reddit  |    BURL|   Servo|  Servo+|     Ada|    Ada+|
|:-------|-------:|-------:|-------:|-------:|-------:|
|Sum     |145.38ms|437.25ms|484.67ms|162.15ms|214.23ms|
|Min     | 12.56ns| 25.50ns| 32.51ns| 53.83ns| 54.32ns|
|Max     | 10.63µs| 48.15µs| 48.17µs| 20.41µs| 20.46µs|
|Mean    |145.38ns|437.25ns|484.67ns|162.15ns|214.23ns|
|Factor  |   1.000|   3.008|   3.334|   1.115|   1.474|

## Methodology

- A "subdatapoint" is how long it takes for the timed operation to run 1000 times.

- A datapoint is calculated by repeatedly calculating subdatapoints until the most recent 8 are within 5% of each other, averaging those subdatapoints, then dividing by 1000.

  - This is the "average time it takes to parse {url} with {parser}".

  - This mostly eliminates noise where background processes on my computer cause random hiccups.

- A more complete breakdown of timing info is generated to let me diagnose performance issues, but for practicality only summarized tables are shown above.

## Columns

- BURL refers to Better URL, specifically with the `psl` feature enabled.

  - The `psl` feature makes every URL with a domain host do a lookup into the [Public Suffix List](https://publicsuffix.org/) and allows for APIs like `BetterUrl::domain_origin`.

- Servo and Ada refer to Servo's URL crate and Ada's URL crate with zero additions.

- Servo+ and Ada+ refer to Servo's URL crate and Ada's URL crate "plus" Better URL's `DomainHostDetails::parse_unchecked`.

  - This should give a reasonably accurate simulation of the slowdown they would have if PSL support was added to them.

## Rows

- "Sum" refers to the sum of each parser's datapoints.

- "Min" and "Max" refer to the minimum and maximum values of each parser's datapoints.

- "Mean" refers to the average of each parser's datapoints.

- "Factor" refers to how much slower each parser is than Better URL by dividing their "Sum" rows.

  - A number above 1 means Better URL is faster and a number below 1 means Better URL is slower.

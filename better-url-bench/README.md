# Better URL Bench

A basic benchmarker for [Better URL](../better-url), including comparing it with Servo's URL crate and Ada's URL crate.

Licensed under the Affero General Public License V3 or later.

https://www.gnu.org/licenses/agpl-3.0.html



# Findings

Please note that this is comparing against Servo's URL crate (`url`) at version 2.5.9 and Ada's URL crate (`ada-url`) at a prerelease version of 4.1.1.

Presumably future versions of those crates will have optimizations that make the below numbers wrong.

## Parsing URLs

- These are done on the same computer as [../benchmarks.md](../benchmarks.md).

- The top100 and wikipedia tables use [Ada's Various URL Datasets](https://github.com/ada-url/url-various-datasets).

- The reddit table uses [Smythp's reddit links dataset](https://github.com/smythp/reddit_links_dataset).

|top100  |    BURL|   Servo|  Servo+|     Ada|    Ada+|
|:-------|-------:|-------:|-------:|-------:|-------:|
|Sum     | 16.02ms| 54.34ms| 59.35ms| 10.73ms| 14.32ms|
|Min     |  8.33ns| 20.07ns| 19.10ns| 45.88ns| 48.16ns|
|Max     |  1.05µs|  5.97µs|  6.04µs|  2.93µs|  2.91µs|
|Mean    |160.13ns|543.18ns|593.31ns|107.30ns|143.17ns|
|Factor  |   1.000|   3.392|   3.705|   0.670|   0.894|

|wikipedia_100k|    BURL|   Servo|  Servo+|     Ada|    Ada+|
|:-------------|-------:|-------:|-------:|-------:|-------:|
|Sum           | 13.91ms| 41.51ms| 46.00ms| 11.27ms| 14.73ms|
|Min           | 15.59ns| 28.09ns| 29.88ns| 64.65ns| 69.10ns|
|Max           |635.78ns|  3.14µs|  3.20µs|908.59ns|626.98ns|
|Mean          |139.10ns|415.12ns|460.04ns|112.74ns|147.28ns|
|Factor        |   1.000|   2.984|   3.307|   0.810|   1.059|

|reddit  |    BURL|   Servo|  Servo+|     Ada|    Ada+|
|:-------|-------:|-------:|-------:|-------:|-------:|
|Sum     |145.69ms|438.21ms|481.62ms|104.53ms|138.80ms|
|Min     | 12.05ns| 27.17ns| 28.52ns| 53.98ns| 56.74ns|
|Max     | 10.65µs| 45.02µs| 45.15µs|  3.63µs|  3.68µs|
|Mean    |145.69ns|438.21ns|481.62ns|104.53ns|138.80ns|
|Factor  |   1.000|   3.008|   3.306|   0.717|   0.953|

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

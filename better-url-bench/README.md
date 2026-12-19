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

## Without PSL

|top100 |     BURL|  Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:------|--------:|---------:|---------:|---------:|---------:|---------:|
|Sum    |  8.852ms|   7.052ms|  51.038ms|  51.527ms|  10.397ms|  11.658ms|
|Min    | 12.844ns|  10.049ns|  20.078ns|  20.456ns|  45.714ns|  46.093ns|
|Max    |  1.197µs| 274.668ns|   4.383µs|   4.383µs|   2.794µs|   2.795µs|
|Mean   | 88.489ns|  70.500ns| 510.221ns| 515.110ns| 103.934ns| 116.543ns|
|Factor |    1.000|     0.797|     5.766|     5.821|     1.175|     1.317|

|wikipedia_100k |      BURL|  Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:--------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum            |   8.511ms|   6.758ms|  40.173ms|  40.660ms|  10.866ms|  12.113ms|
|Min            |  22.162ns|  10.745ns|  26.499ns|  26.882ns|  63.203ns|  63.585ns|
|Max            | 372.642ns| 231.513ns|   2.866µs|   2.871µs| 543.192ns| 555.279ns|
|Mean           |  85.110ns|  67.581ns| 401.730ns| 406.603ns| 108.659ns| 121.133ns|
|Factor         |     1.000|     0.794|     4.720|     4.777|     1.277|     1.423|

|reddit |     BURL| Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:------|--------:|--------:|---------:|---------:|---------:|---------:|
|Sum    | 87.294ms| 67.942ms| 424.710ms| 429.399ms| 101.022ms| 113.016ms|
|Min    | 17.073ns| 10.377ns|  25.488ns|  25.855ns|  54.743ns|  55.120ns|
|Max    |  6.946µs|  6.732µs|  43.776µs|  43.781µs|   3.774µs|   3.787µs|
|Mean   | 87.294ns| 67.942ns| 424.710ns| 429.399ns| 101.022ns| 113.016ns|
|Factor |    1.000|    0.778|     4.865|     4.919|     1.157|     1.295|

## With PSL

|top100 |      BURL|  Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum    |  10.720ms|   8.791ms|  54.934ms|  57.179ms|  10.490ms|  13.638ms|
|Min    |  13.261ns|  10.048ns|  20.421ns|  20.799ns|  47.072ns|  47.449ns|
|Max    |   1.354µs| 275.382ns|   4.857µs|   4.880µs|   2.779µs|   2.780µs|
|Mean   | 107.162ns|  87.883ns| 549.171ns| 571.616ns| 104.865ns| 136.342ns|
|Factor |     1.000|     0.820|     5.125|     5.334|     0.979|     1.272|

|wikipedia_100k |      BURL|  Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:--------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum            |  10.182ms|   8.578ms|  42.106ms|  44.332ms|  11.047ms|  14.144ms|
|Min            |  20.837ns|  11.092ns|  26.113ns|  26.492ns|  64.134ns|  64.513ns|
|Max            | 418.748ns| 287.929ns|   3.325µs|   3.347µs| 596.692ns| 626.762ns|
|Mean           | 101.819ns|  85.780ns| 421.056ns| 443.315ns| 110.472ns| 141.443ns|
|Factor         |     1.000|     0.842|     4.135|     4.354|     1.085|     1.389|

|reddit |      BURL| Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:------|---------:|--------:|---------:|---------:|---------:|---------:|
|Sum    | 105.956ms| 85.612ms| 445.496ms| 467.302ms| 102.143ms| 132.500ms|
|Min    |  17.200ns| 10.380ns|  25.639ns|  26.016ns|  54.935ns|  55.313ns|
|Max    |   6.971µs|  6.776µs|  50.153µs|  50.175µs|   3.722µs|   3.757µs|
|Mean   | 105.956ns| 85.612ns| 445.496ns| 467.302ns| 102.143ns| 132.500ns|
|Factor |     1.000|    0.808|     4.205|     4.410|     0.964|     1.251|

## Methodology

- A "subdatapoint" is how long it takes for the timed operation to run 1000 times.

- A datapoint is calculated by repeatedly calculating subdatapoints until the most recent 8 are within 5% of each other, averaging those subdatapoints, then dividing by 1000.

  - This is the "average time it takes to parse {url} with {parser}".

  - This mostly eliminates noise where background processes on my computer cause random hiccups.

- A more complete breakdown of timing info is generated to let me diagnose performance issues, but for practicality only summarized tables are shown above.

## Columns

- BURL refers to Better URL's `BetterUrl::new`.

- Ref BURL refers to Better URL's `RefBetterUrl::new`.

- Servo and Ada refer to Servo's URL crate and Ada's URL crate with zero additions.

- Servo+ and Ada+ refer to Servo's URL crate and Ada's URL crate "plus" Better URL's `DomainHostDetails::parse_unchecked`.

## Rows

- "Sum" refers to the sum of each parser's datapoints.

- "Min" and "Max" refer to the minimum and maximum values of each parser's datapoints.

- "Mean" refers to the average of each parser's datapoints.

- "Factor" refers to how much slower each parser is than Better URL by dividing their "Sum" rows.

  - A number above 1 means Better URL is faster and a number below 1 means Better URL is slower.

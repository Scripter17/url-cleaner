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

### Without PSL

|top100 |     BURL|  Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:------|--------:|---------:|---------:|---------:|---------:|---------:|
|Sum    |  9.213ms|   7.306ms|  52.157ms|  52.621ms|  10.666ms|  11.840ms|
|Min    | 12.969ns|  10.405ns|  21.151ns|  21.541ns|  48.025ns|  48.419ns|
|Max    |  1.221µs| 285.680ns|   4.561µs|   4.561µs|   2.941µs|   2.941µs|
|Mean   | 92.097ns|  73.036ns| 521.407ns| 526.052ns| 106.626ns| 118.368ns|
|Factor |    1.000|     0.793|     5.661|     5.712|     1.158|     1.285|

|wikipedia_100k |      BURL|  Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:--------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum            |   8.604ms|   6.923ms|  41.446ms|  41.915ms|  11.316ms|  12.523ms|
|Min            |  20.171ns|  11.127ns|  26.447ns|  26.824ns|  66.528ns|  66.919ns|
|Max            | 397.071ns| 285.661ns|   3.064µs|   3.068µs| 586.294ns| 598.159ns|
|Mean           |  86.042ns|  69.233ns| 414.459ns| 419.148ns| 113.162ns| 125.230ns|
|Factor         |     1.000|     0.805|     4.817|     4.871|     1.315|     1.455|

|reddit |     BURL| Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:------|--------:|--------:|---------:|---------:|---------:|---------:|
|Sum    | 92.572ms| 70.370ms| 430.745ms| 435.171ms| 103.371ms| 114.530ms|
|Min    | 16.617ns| 10.718ns|  26.321ns|  26.700ns|  55.312ns|  55.694ns|
|Max    |  6.992µs|  6.724µs|  45.210µs|  45.215µs|   3.781µs|   3.793µs|
|Mean   | 92.572ns| 70.370ns| 430.745ns| 435.171ns| 103.371ns| 114.530ns|
|Factor |    1.000|    0.760|     4.653|     4.701|     1.117|     1.237|

### With PSL

|top100 |      BURL|  Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum    |  11.123ms|   9.110ms|  55.297ms|  57.541ms|  10.590ms|  13.753ms|
|Min    |  13.833ns|  10.049ns|  20.085ns|  20.462ns|  46.136ns|  46.513ns|
|Max    |   1.542µs| 277.955ns|   4.870µs|   4.893µs|   2.791µs|   2.791µs|
|Mean   | 111.194ns|  91.072ns| 552.802ns| 575.232ns| 105.863ns| 137.491ns|
|Factor |     1.000|     0.819|     4.971|     5.173|     0.952|     1.236|

|wikipedia_100k |      BURL|  Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:--------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum            |  10.253ms|   8.669ms|  42.117ms|  44.304ms|  11.107ms|  14.174ms|
|Min            |  22.507ns|  10.745ns|  25.685ns|  26.064ns|  64.081ns|  64.459ns|
|Max            | 423.605ns| 336.190ns|   3.316µs|   3.337µs| 581.886ns| 611.619ns|
|Mean           | 102.531ns|  86.691ns| 421.166ns| 443.039ns| 111.070ns| 141.742ns|
|Factor         |     1.000|     0.846|     4.108|     4.321|     1.083|     1.382|

|reddit |      BURL| Ref BURL|     Servo|    Servo+|       Ada|      Ada+|
|:------|---------:|--------:|---------:|---------:|---------:|---------:|
|Sum    | 107.755ms| 87.600ms| 451.253ms| 473.086ms| 102.826ms| 133.308ms|
|Min    |  17.748ns| 10.719ns|  25.638ns|  26.014ns|  55.224ns|  55.602ns|
|Max    |   7.201µs|  7.013µs|  52.057µs|  52.080µs|   3.780µs|   3.814µs|
|Mean   | 107.755ns| 87.600ns| 451.253ns| 473.086ns| 102.826ns| 133.308ns|
|Factor |     1.000|    0.813|     4.188|     4.390|     0.954|     1.237|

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

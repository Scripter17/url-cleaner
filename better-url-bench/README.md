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

|parse-top100-without-psl |     BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:------------------------|--------:|---------:|---------:|---------:|---------:|---------:|
|Sum                      |  8.965ms|   7.117ms|  56.123ms|  56.583ms|  10.574ms|  11.737ms|
|Min                      | 15.584ns|  10.047ns|  20.080ns|  21.146ns|  46.651ns|  47.717ns|
|Max                      |  1.216µs| 331.252ns|   6.659µs|   6.664µs|   2.887µs|   2.888µs|
|Mean                     | 89.622ns|  71.146ns| 561.053ns| 565.655ns| 105.704ns| 117.336ns|
|Factor                   |    1.000|     0.794|     6.260|     6.312|     1.179|     1.309|

|parse-wikipedia_100k-without-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:--------------------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                              |   8.456ms|   6.822ms|  41.733ms|  42.195ms|  11.130ms|  12.298ms|
|Min                              |  22.846ns|  11.096ns|  27.693ns|  28.758ns|  65.217ns|  66.280ns|
|Max                              | 405.801ns| 299.590ns|   3.396µs|   3.400µs| 907.233ns|   1.017µs|
|Mean                             |  84.563ns|  68.219ns| 417.329ns| 421.946ns| 111.301ns| 122.981ns|
|Factor                           |     1.000|     0.807|     4.935|     4.990|     1.316|     1.454|

|parse-reddit-without-psl |     BURL|    RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:------------------------|--------:|--------:|---------:|---------:|---------:|---------:|
|Sum                      | 88.086ms| 68.777ms| 442.422ms| 446.870ms| 102.671ms| 113.968ms|
|Min                      | 19.738ns| 10.714ns|  26.760ns|  27.792ns|  56.026ns|  57.092ns|
|Max                      |  6.929µs|  6.730µs|  49.504µs|  49.508µs|   3.769µs|   3.781µs|
|Mean                     | 88.086ns| 68.777ns| 442.422ns| 446.870ns| 102.671ns| 113.968ns|
|Factor                   |    1.000|    0.781|     5.023|     5.073|     1.166|     1.294|

|join-urltestdata-without-psl |      BURL|     Servo|       Ada|
|:----------------------------|---------:|---------:|---------:|
|Sum                          |   2.659ms|   4.949ms|   7.704ms|
|Min                          |  11.929ns|  17.988ns| 151.233ns|
|Max                          | 863.179ns|   1.301µs|   1.363µs|
|Mean                         | 143.052ns| 266.285ns| 414.508ns|
|Factor                       |     1.000|     1.861|     2.898|

|get-scheme-top100-without-psl | BURL string| BURL typed|     Servo|       Ada|
|:-----------------------------|-----------:|----------:|---------:|---------:|
|Sum                           |    92.498µs|  258.110µs| 216.214µs| 399.893µs|
|Min                           |     0.889ns|    1.451ns|   0.805ns|   0.806ns|
|Max                           |     2.066ns|    5.558ns|   5.389ns|  33.935ns|
|Mean                          |     0.925ns|    2.580ns|   2.161ns|   3.998ns|
|Factor                        |       1.000|      2.790|     2.337|     4.323|

|get-username-top100-without-psl | BURL string| BURL typed|     Servo|       Ada|
|:-------------------------------|-----------:|----------:|---------:|---------:|
|Sum                             |   219.602µs|  309.065µs| 387.472µs| 425.802µs|
|Min                             |     0.804ns|    1.471ns|   0.805ns|   0.804ns|
|Max                             |    18.348ns|   21.255ns|  20.217ns|  34.053ns|
|Mean                            |     2.195ns|    3.090ns|   3.874ns|   4.257ns|
|Factor                          |       1.000|      1.407|     1.764|     1.939|

|get-password-top100-without-psl | BURL string| BURL typed|     Servo|       Ada|
|:-------------------------------|-----------:|----------:|---------:|---------:|
|Sum                             |   327.480µs|  403.029µs| 429.294µs| 482.184µs|
|Min                             |     0.802ns|    2.101ns|   1.103ns|   0.802ns|
|Max                             |    19.139ns|   22.359ns|  21.739ns|  34.076ns|
|Mean                            |     3.274ns|    4.029ns|   4.292ns|   4.820ns|
|Factor                          |       1.000|      1.231|     1.311|     1.472|

|get-host-top100-without-psl | BURL string| BURL typed| Servo string| Servo typed|       Ada|
|:---------------------------|-----------:|----------:|------------:|-----------:|---------:|
|Sum                         |   239.364µs|  944.850µs|    305.723µs|   840.837µs| 409.008µs|
|Min                         |     0.774ns|    1.736ns|      0.774ns|     2.413ns|   0.775ns|
|Max                         |    17.122ns|   38.455ns|     18.913ns|    34.260ns|  32.991ns|
|Mean                        |     2.393ns|    9.446ns|      3.056ns|     8.406ns|   4.089ns|
|Factor                      |       1.000|      3.947|        1.277|       3.513|     1.709|

|get-path-top100-without-psl | BURL string| BURL typed|     Servo|       Ada|
|:---------------------------|-----------:|----------:|---------:|---------:|
|Sum                         |   216.915µs|  982.076µs| 387.572µs| 520.438µs|
|Min                         |     0.777ns|    2.031ns|   0.780ns|   0.780ns|
|Max                         |    18.505ns|   23.413ns|  21.301ns|  36.374ns|
|Mean                        |     2.168ns|    9.818ns|   3.875ns|   5.203ns|
|Factor                      |       1.000|      4.527|     1.787|     2.399|

|get-query-top100-without-psl | BURL string| BURL typed|     Servo|       Ada|
|:----------------------------|-----------:|----------:|---------:|---------:|
|Sum                          |   234.343µs|  822.298µs| 253.316µs| 426.831µs|
|Min                          |     1.064ns|    1.774ns|   1.067ns|   0.778ns|
|Max                          |    18.136ns|   22.498ns|  19.415ns|  31.891ns|
|Mean                         |     2.343ns|    8.220ns|   2.532ns|   4.267ns|
|Factor                       |       1.000|      3.509|     1.081|     1.821|

|get-fragment-top100-without-psl | BURL string| BURL typed|     Servo|       Ada|
|:-------------------------------|-----------:|----------:|---------:|---------:|
|Sum                             |   211.934µs|  341.285µs| 272.584µs| 408.201µs|
|Min                             |     1.083ns|    2.028ns|   1.081ns|   0.776ns|
|Max                             |    18.270ns|   20.172ns|  18.375ns|  27.932ns|
|Mean                            |     2.119ns|    3.412ns|   2.725ns|   4.081ns|
|Factor                          |       1.000|      1.610|     1.286|     1.926|

## With PSL

|parse-top100-with-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:---------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                   |  11.076ms|   8.955ms|  53.508ms|  55.724ms|  10.517ms|  13.674ms|
|Min                   |  15.577ns|  10.048ns|  20.087ns|  21.145ns|  47.230ns|  48.294ns|
|Max                   |   1.478µs| 427.149ns|   5.837µs|   5.858µs|   2.790µs|   2.791µs|
|Mean                  | 110.727ns|  89.526ns| 534.918ns| 557.063ns| 105.139ns| 136.697ns|
|Factor                |     1.000|     0.809|     4.831|     5.031|     0.950|     1.235|

|parse-wikipedia_100k-with-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:-----------------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                           |  10.424ms|   8.669ms|  40.233ms|  42.439ms|  11.108ms|  14.282ms|
|Min                           |  23.182ns|  11.438ns|  26.829ns|  27.891ns|  63.632ns|  64.738ns|
|Max                           | 500.095ns| 206.401ns|   3.053µs|   3.076µs| 592.407ns| 636.657ns|
|Mean                          | 104.240ns|  86.685ns| 402.326ns| 424.393ns| 111.077ns| 142.818ns|
|Factor                        |     1.000|     0.832|     3.860|     4.071|     1.066|     1.370|

|parse-reddit-with-psl |      BURL|    RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:---------------------|---------:|--------:|---------:|---------:|---------:|---------:|
|Sum                   | 109.945ms| 87.968ms| 430.124ms| 452.098ms| 103.537ms| 134.737ms|
|Min                   |  20.466ns| 11.429ns|  26.589ns|  27.656ns|  55.884ns|  56.949ns|
|Max                   |   7.230µs|  7.026µs|  45.998µs|  46.020µs|   3.686µs|   3.719µs|
|Mean                  | 109.945ns| 87.968ns| 430.124ns| 452.098ns| 103.537ns| 134.737ns|
|Factor                |     1.000|    0.800|     3.912|     4.112|     0.942|     1.225|

|join-urltestdata-with-psl |      BURL|     Servo|       Ada|
|:-------------------------|---------:|---------:|---------:|
|Sum                       |   2.677ms|   4.892ms|   7.656ms|
|Min                       |  12.112ns|  17.147ns| 151.472ns|
|Max                       | 812.642ns|   1.273µs|   1.316µs|
|Mean                      | 144.040ns| 263.198ns| 411.963ns|
|Factor                    |     1.000|     1.827|     2.860|

|get-scheme-top100-with-psl | BURL string| BURL typed|     Servo|       Ada|
|:--------------------------|-----------:|----------:|---------:|---------:|
|Sum                        |    90.230µs|  251.987µs| 211.278µs| 424.404µs|
|Min                        |     0.888ns|    1.450ns|   0.801ns|   0.802ns|
|Max                        |     1.897ns|    5.073ns|   4.569ns|  31.147ns|
|Mean                       |     0.902ns|    2.519ns|   2.112ns|   4.243ns|
|Factor                     |       1.000|      2.793|     2.342|     4.704|

|get-username-top100-with-psl | BURL string| BURL typed|     Servo|       Ada|
|:----------------------------|-----------:|----------:|---------:|---------:|
|Sum                          |   225.805µs|  315.411µs| 394.778µs| 433.748µs|
|Min                          |     0.830ns|    1.517ns|   0.831ns|   0.831ns|
|Max                          |    18.945ns|   21.832ns|  20.349ns|  33.981ns|
|Mean                         |     2.257ns|    3.153ns|   3.947ns|   4.336ns|
|Factor                       |       1.000|      1.397|     1.748|     1.921|

|get-password-top100-with-psl | BURL string| BURL typed|     Servo|       Ada|
|:----------------------------|-----------:|----------:|---------:|---------:|
|Sum                          |   334.749µs|  408.219µs| 447.757µs| 432.901µs|
|Min                          |     0.803ns|    2.107ns|   1.105ns|   0.805ns|
|Max                          |    21.034ns|   22.185ns|  21.839ns|  34.033ns|
|Mean                         |     3.346ns|    4.081ns|   4.476ns|   4.328ns|
|Factor                       |       1.000|      1.219|     1.338|     1.293|

|get-host-top100-with-psl | BURL string| BURL typed| Servo string| Servo typed|       Ada|
|:------------------------|-----------:|----------:|------------:|-----------:|---------:|
|Sum                      |   247.581µs|  975.637µs|    316.165µs|   868.075µs| 443.321µs|
|Min                      |     0.801ns|    1.795ns|      0.802ns|     2.497ns|   0.802ns|
|Max                      |    18.880ns|   41.233ns|     18.997ns|    34.419ns|  33.136ns|
|Mean                     |     2.475ns|    9.753ns|      3.161ns|     8.678ns|   4.432ns|
|Factor                   |       1.000|      3.941|        1.277|       3.506|     1.791|

|get-path-top100-with-psl | BURL string| BURL typed|     Servo|       Ada|
|:------------------------|-----------:|----------:|---------:|---------:|
|Sum                      |   218.912µs|  960.692µs| 380.623µs| 489.020µs|
|Min                      |     0.775ns|    2.022ns|   0.777ns|   0.778ns|
|Max                      |    18.049ns|   23.376ns|  19.238ns|  34.941ns|
|Mean                     |     2.188ns|    9.604ns|   3.805ns|   4.889ns|
|Factor                   |       1.000|      4.388|     1.739|     2.234|

|get-query-top100-with-psl | BURL string| BURL typed|     Servo|       Ada|
|:-------------------------|-----------:|----------:|---------:|---------:|
|Sum                       |   246.893µs|  852.196µs| 262.908µs| 477.582µs|
|Min                       |     1.101ns|    1.836ns|   1.101ns|   0.800ns|
|Max                       |    19.547ns|   22.615ns|  21.527ns|  34.111ns|
|Mean                      |     2.468ns|    8.519ns|   2.628ns|   4.774ns|
|Factor                    |       1.000|      3.452|     1.065|     1.934|

|get-fragment-top100-with-psl | BURL string| BURL typed|     Servo|       Ada|
|:----------------------------|-----------:|----------:|---------:|---------:|
|Sum                          |   224.121µs|  356.256µs| 284.079µs| 461.201µs|
|Min                          |     1.101ns|    2.093ns|   1.104ns|   0.802ns|
|Max                          |    19.497ns|   19.682ns|  18.621ns|  35.690ns|
|Mean                         |     2.241ns|    3.561ns|   2.840ns|   4.611ns|
|Factor                       |       1.000|      1.590|     1.268|     2.058|

## IDNA

|domain-to-ascii |      BURL|     Servo|       Ada|
|:---------------|---------:|---------:|---------:|
|Sum             |  51.894µs|  86.720µs|  83.104µs|
|Min             |  16.637ns|  16.314ns|  10.076ns|
|Max             |   1.855µs|   2.199µs|   8.764µs|
|Mean            | 232.710ns| 388.880ns| 372.664ns|
|Factor          |     1.000|     1.671|     1.601|

|ascii-to-ascii |      BURL|     Servo|      Ada|
|:--------------|---------:|---------:|--------:|
|Sum            |   3.057µs|  42.183µs|  3.647µs|
|Min            |  16.304ns|  16.925ns| 18.083ns|
|Max            | 142.624ns|   2.091µs| 89.247ns|
|Mean           |  25.057ns| 345.765ns| 29.891ns|
|Factor         |     1.000|    13.799|    1.193|

|unicode-to-ascii |      BURL|     Servo|       Ada|
|:----------------|---------:|---------:|---------:|
|Sum              |  47.176µs|  42.336µs|  77.371µs|
|Min              | 106.772ns|  73.940ns|  60.893ns|
|Max              |   1.814µs|   2.121µs|   8.626µs|
|Mean             | 467.094ns| 419.168ns| 766.050ns|
|Factor           |     1.000|     0.897|     1.640|

|domain-to-unicode |      BURL|     Servo|       Ada|
|:-----------------|---------:|---------:|---------:|
|Sum               |  71.867µs|  80.630µs|  92.280µs|
|Min               |  33.289ns|  19.512ns|  10.782ns|
|Max               |   1.723µs|   2.099µs|   3.600µs|
|Mean              | 322.275ns| 361.571ns| 413.814ns|
|Factor            |     1.000|     1.122|     1.284|

|ascii-to-unicode |      BURL|     Servo|       Ada|
|:----------------|---------:|---------:|---------:|
|Sum              |  47.163µs|  50.623µs|  72.379µs|
|Min              |  33.172ns|  19.808ns|  10.879ns|
|Max              |   1.735µs|   2.101µs|   3.726µs|
|Mean             | 386.578ns| 414.945ns| 593.274ns|
|Factor           |     1.000|     1.073|     1.535|

|unicode-to-unicode |      BURL|     Servo|       Ada|
|:------------------|---------:|---------:|---------:|
|Sum                |  26.138µs|  31.742µs|  21.865µs|
|Min                | 104.944ns| 129.585ns|  99.976ns|
|Max                |   1.019µs|   2.137µs| 981.738ns|
|Mean               | 258.793ns| 314.273ns| 216.490ns|
|Factor             |     1.000|     1.214|     0.837|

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

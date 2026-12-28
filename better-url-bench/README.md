# Better URL Bench

A basic benchmarker for [Better URL](../better-url), including comparing it with Servo's URL crate and Ada's URL crate.

Licensed under the Affero General Public License V3 or later.

https://www.gnu.org/licenses/agpl-3.0.html



# Findings

Please note that this is comparing against Servo's URL crate (`url`) at version 2.5.9 and Ada's URL crate (`ada-url`) at a prerelease version of 4.1.1.

Presumably future versions of those crates will have optimizations that make the below numbers wrong.

## Methodology

- A "subdatapoint" is how long it takes for the timed operation to run 1000 times.

- A datapoint is calculated by repeatedly calculating subdatapoints until the most recent 8 are within 5% of each other, averaging those subdatapoints, then dividing by 1000.

  - This is the "average time it takes to parse {url} with {parser}".

  - This mostly eliminates noise where background processes on my computer cause random hiccups.

- A more complete breakdown of timing info is generated to let me diagnose performance issues, but for practicality only summarized tables are shown above.

## Columns

- `BURL` refers to Better URL's `BetterUrl`.

  - `BURL String` refers to Better URL using string-based APIs.

  - `BURL Typed` refers to Better URL using typed APIs.

- `RBURL` refers to Better URL's `RefBetterUrl`.

- `Servo` refers to Servo's URL crate with zero additions.

- `Servo+`` refers to Servo's URL crate "plus" Better URL's `DomainHostDetails::parse_unchecked`.

- `Ada` refers to Ada's URL crate with zero additions.

- `Ada+`` refers Ada's URL crate "plus" Better URL's `DomainHostDetails::parse_unchecked`.

## Rows

- `Sum` refers to the sum of each parser's datapoints.

- `Min` and `Max` refer to the minimum and maximum values of each parser's datapoints.

- `Mean` refers to the average of each parser's datapoints.

- `P{num} of factors` refers to the {num}th percentile of the comparison's factors.

  - A factor is the compairson's datapoint for a row divided by the first parser's datapoint for the same row.

- `Factor of sums` refers to the comparison's `Sum` row divided by the first parser's `Sum` row.

## Data

- These are done on the same computer as [../benchmarks.md](../benchmarks.md).

- The top100 and wikipedia tables use [Ada's Various URL Datasets](https://github.com/ada-url/url-various-datasets).

- The reddit table uses [Smythp's reddit links dataset](https://github.com/smythp/reddit_links_dataset).

# Parse/Join Without PSL

|parse-top100-without-psl |     BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:------------------------|--------:|---------:|---------:|---------:|---------:|---------:|
|Sum                      |  8.704ms|   6.853ms|  57.007ms|  57.476ms|  10.772ms|  11.998ms|
|Min                      | 16.134ns|  10.409ns|  20.797ns|  21.894ns|  48.228ns|  49.331ns|
|Max                      |  1.458µs| 292.852ns|   6.904µs|   6.908µs|   3.005µs|   3.007µs|
|Mean                     | 87.017ns|  68.505ns| 569.896ns| 574.582ns| 107.684ns| 119.945ns|
|Factor of sums           |    1.000|     0.787|     6.549|     6.603|     1.238|     1.378|
|P1 of factors            |    1.000|     0.151|     2.967|     2.999|     0.720|     0.815|
|P5 of factors            |    1.000|     0.770|     3.987|     4.048|     1.052|     1.175|
|P10 of factors           |    1.000|     0.786|     4.408|     4.468|     1.126|     1.272|
|P25 of factors           |    1.000|     0.799|     5.242|     5.299|     1.180|     1.329|
|P50 of factors           |    1.000|     0.806|     6.111|     6.166|     1.229|     1.377|
|P75 of factors           |    1.000|     0.813|     7.188|     7.242|     1.281|     1.427|
|P90 of factors           |    1.000|     0.832|     8.948|     8.998|     1.341|     1.486|
|P95 of factors           |    1.000|     0.851|    10.667|    10.716|     1.384|     1.523|
|P99 of factors           |    1.000|     0.883|    13.564|    13.610|     2.391|     2.547|

|parse-wikipedia_100k-without-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:--------------------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                              |   7.932ms|   6.373ms|  41.622ms|  42.086ms|  11.273ms|  12.483ms|
|Min                              |  23.880ns|  11.436ns|  26.729ns|  27.798ns|  64.244ns|  65.312ns|
|Max                              | 308.551ns| 295.306ns|   3.276µs|   3.281µs| 572.156ns| 583.951ns|
|Mean                             |  79.317ns|  63.729ns| 416.217ns| 420.862ns| 112.727ns| 124.833ns|
|Factor of sums                   |     1.000|     0.803|     5.248|     5.306|     1.421|     1.574|
|P1 of factors                    |     1.000|     0.750|     4.135|     4.185|     1.072|     1.203|
|P5 of factors                    |     1.000|     0.798|     4.588|     4.647|     1.193|     1.345|
|P10 of factors                   |     1.000|     0.799|     4.705|     4.765|     1.228|     1.382|
|P25 of factors                   |     1.000|     0.802|     4.971|     5.030|     1.263|     1.420|
|P50 of factors                   |     1.000|     0.804|     5.187|     5.247|     1.291|     1.448|
|P75 of factors                   |     1.000|     0.807|     5.526|     5.585|     1.325|     1.481|
|P90 of factors                   |     1.000|     0.822|     5.887|     5.945|     1.390|     1.550|
|P95 of factors                   |     1.000|     0.828|     6.183|     6.240|     2.725|     2.863|
|P99 of factors                   |     1.000|     0.863|     6.888|     6.944|     2.837|     2.977|

|parse-reddit-without-psl |     BURL|    RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:------------------------|--------:|--------:|---------:|---------:|---------:|---------:|
|Sum                      | 83.934ms| 64.802ms| 443.977ms| 448.469ms| 103.674ms| 115.320ms|
|Min                      | 20.070ns| 11.083ns|  26.327ns|  27.392ns|  55.659ns|  56.725ns|
|Max                      |  6.753µs|  6.587µs|  49.517µs|  49.521µs|   3.656µs|   3.668µs|
|Mean                     | 83.934ns| 64.802ns| 443.977ns| 448.469ns| 103.674ns| 115.320ns|
|Factor of sums           |    1.000|    0.772|     5.290|     5.343|     1.235|     1.374|
|P1 of factors            |    1.000|    0.149|     2.022|     2.064|     0.717|     0.811|
|P5 of factors            |    1.000|    0.456|     2.841|     2.875|     0.988|     1.102|
|P10 of factors           |    1.000|    0.766|     3.677|     3.735|     1.082|     1.219|
|P25 of factors           |    1.000|    0.797|     4.228|     4.285|     1.132|     1.279|
|P50 of factors           |    1.000|    0.805|     5.169|     5.224|     1.195|     1.346|
|P75 of factors           |    1.000|    0.816|     6.138|     6.192|     1.258|     1.408|
|P90 of factors           |    1.000|    0.835|     7.255|     7.309|     1.341|     1.491|
|P95 of factors           |    1.000|    0.857|     7.762|     7.816|     2.794|     2.876|
|P99 of factors           |    1.000|    0.907|     8.668|     8.720|     3.866|     3.924|

|join-urltestdata-without-psl |      BURL|     Servo|       Ada|
|:----------------------------|---------:|---------:|---------:|
|Sum                          |   2.602ms|   4.851ms|   7.547ms|
|Min                          |  11.474ns|  17.396ns| 146.351ns|
|Max                          | 825.768ns|   1.258µs|   1.321µs|
|Mean                         | 140.031ns| 261.036ns| 406.093ns|
|Factor of sums               |     1.000|     1.864|     2.900|
|P1 of factors                |     1.000|     0.742|     1.116|
|P5 of factors                |     1.000|     0.980|     1.531|
|P10 of factors               |     1.000|     1.089|     2.014|
|P25 of factors               |     1.000|     1.328|     2.561|
|P50 of factors               |     1.000|     1.808|     3.174|
|P75 of factors               |     1.000|     2.319|     3.938|
|P90 of factors               |     1.000|     2.891|     5.379|
|P95 of factors               |     1.000|     3.649|     9.781|
|P99 of factors               |     1.000|     5.833|    14.940|

## Parse/Join With PSL

|parse-top100-with-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:---------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                   |  10.525ms|   8.443ms|  52.778ms|  55.050ms|  10.591ms|  13.761ms|
|Min                   |  15.578ns|  10.046ns|  20.084ns|  21.143ns|  47.218ns|  48.282ns|
|Max                   |   1.184µs| 397.156ns|   5.746µs|   5.768µs|   2.767µs|   2.768µs|
|Mean                  | 105.213ns|  84.406ns| 527.616ns| 550.327ns| 105.878ns| 137.566ns|
|Factor of sums        |     1.000|     0.802|     5.015|     5.231|     1.006|     1.308|
|P1 of factors         |     1.000|     0.131|     2.462|     2.588|     0.602|     0.817|
|P5 of factors         |     1.000|     0.782|     3.113|     3.345|     0.845|     1.115|
|P10 of factors        |     1.000|     0.794|     3.399|     3.629|     0.894|     1.200|
|P25 of factors        |     1.000|     0.805|     4.099|     4.324|     0.951|     1.267|
|P50 of factors        |     1.000|     0.817|     4.750|     4.976|     1.001|     1.317|
|P75 of factors        |     1.000|     0.832|     5.473|     5.686|     1.046|     1.360|
|P90 of factors        |     1.000|     0.848|     6.771|     6.982|     1.091|     1.399|
|P95 of factors        |     1.000|     0.861|     8.106|     8.318|     1.133|     1.426|
|P99 of factors        |     1.000|     0.895|    10.261|    10.453|     1.939|     2.251|

|parse-wikipedia_100k-with-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:-----------------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                           |   9.860ms|   8.197ms|  40.163ms|  42.395ms|  11.178ms|  14.376ms|
|Min                           |  23.569ns|  11.089ns|  27.091ns|  28.156ns|  65.872ns|  66.935ns|
|Max                           | 481.146ns| 360.020ns|   3.005µs|   3.027µs| 571.288ns| 601.575ns|
|Mean                          |  98.599ns|  81.970ns| 401.625ns| 423.948ns| 111.784ns| 143.757ns|
|Factor of sums                |     1.000|     0.831|     4.073|     4.300|     1.134|     1.458|
|P1 of factors                 |     1.000|     0.778|     3.463|     3.670|     0.902|     1.198|
|P5 of factors                 |     1.000|     0.792|     3.603|     3.824|     0.955|     1.269|
|P10 of factors                |     1.000|     0.800|     3.666|     3.890|     0.976|     1.300|
|P25 of factors                |     1.000|     0.817|     3.878|     4.109|     1.004|     1.333|
|P50 of factors                |     1.000|     0.831|     4.033|     4.265|     1.029|     1.362|
|P75 of factors                |     1.000|     0.844|     4.270|     4.500|     1.061|     1.396|
|P90 of factors                |     1.000|     0.865|     4.529|     4.757|     1.102|     1.441|
|P95 of factors                |     1.000|     0.875|     4.684|     4.906|     2.180|     2.477|
|P99 of factors                |     1.000|     0.912|     5.147|     5.356|     2.269|     2.561|

|parse-reddit-with-psl |      BURL|    RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:---------------------|---------:|--------:|---------:|---------:|---------:|---------:|
|Sum                   | 104.472ms| 82.947ms| 432.293ms| 454.791ms| 104.352ms| 135.439ms|
|Min                   |  20.070ns| 11.083ns|  26.997ns|  28.062ns|  56.135ns|  57.202ns|
|Max                   |   7.027µs|  6.827µs|  45.942µs|  45.973µs|   3.794µs|   3.829µs|
|Mean                  | 104.472ns| 82.947ns| 432.293ns| 454.791ns| 104.352ns| 135.439ns|
|Factor of sums        |     1.000|    0.794|     4.138|     4.353|     0.999|     1.296|
|P1 of factors         |     1.000|    0.130|     2.022|     2.076|     0.612|     0.827|
|P5 of factors         |     1.000|    0.457|     2.521|     2.645|     0.814|     1.071|
|P10 of factors        |     1.000|    0.784|     2.898|     3.119|     0.860|     1.147|
|P25 of factors        |     1.000|    0.807|     3.367|     3.588|     0.899|     1.207|
|P50 of factors        |     1.000|    0.822|     4.059|     4.279|     0.956|     1.276|
|P75 of factors        |     1.000|    0.841|     4.760|     4.984|     1.008|     1.330|
|P90 of factors        |     1.000|    0.859|     5.525|     5.748|     1.082|     1.404|
|P95 of factors        |     1.000|    0.875|     5.870|     6.095|     2.473|     2.711|
|P99 of factors        |     1.000|    0.918|     6.571|     6.786|     3.881|     3.933|

|join-urltestdata-with-psl |      BURL|     Servo|       Ada|
|:-------------------------|---------:|---------:|---------:|
|Sum                       |   2.625ms|   4.760ms|   7.550ms|
|Min                       |  10.471ns|  17.476ns| 146.699ns|
|Max                       | 805.593ns|   1.273µs|   1.344µs|
|Mean                      | 141.221ns| 256.120ns| 406.260ns|
|Factor of sums            |     1.000|     1.814|     2.877|
|P1 of factors             |     1.000|     0.743|     1.132|
|P5 of factors             |     1.000|     0.970|     1.510|
|P10 of factors            |     1.000|     1.072|     1.980|
|P25 of factors            |     1.000|     1.322|     2.503|
|P50 of factors            |     1.000|     1.740|     3.137|
|P75 of factors            |     1.000|     2.254|     3.942|
|P90 of factors            |     1.000|     2.819|     5.436|
|P95 of factors            |     1.000|     3.346|    10.450|
|P99 of factors            |     1.000|     5.839|    16.584|

## Get parts

|get-scheme-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:-----------------|-----------:|----------:|------------:|----------:|
|Sum               |    93.636µs|  260.739µs|    219.555µs|  407.090µs|
|Min               |     0.889ns|    1.453ns|      0.803ns|    0.801ns|
|Max               |     1.968ns|    4.800ns|      5.059ns|   29.220ns|
|Mean              |     0.936ns|    2.607ns|      2.195ns|    4.070ns|
|Factor of sums    |       1.000|      2.785|        2.345|      4.348|
|P1 of factors     |       1.000|      2.436|        2.299|      4.147|
|P5 of factors     |       1.000|      2.754|        2.306|      4.227|
|P10 of factors    |       1.000|      2.759|        2.309|      4.234|
|P25 of factors    |       1.000|      2.792|        2.337|      4.288|
|P50 of factors    |       1.000|      2.798|        2.343|      4.297|
|P75 of factors    |       1.000|      2.802|        2.346|      4.304|
|P90 of factors    |       1.000|      2.805|        2.347|      4.663|
|P95 of factors    |       1.000|      2.807|        2.349|      4.669|
|P99 of factors    |       1.000|      2.823|        2.540|      4.674|

|get-username-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:-------------------|-----------:|----------:|------------:|----------:|
|Sum                 |   216.379µs|  310.077µs|    388.966µs|  427.422µs|
|Min                 |     0.801ns|    1.468ns|      0.802ns|    0.802ns|
|Max                 |    15.281ns|   20.967ns|     19.296ns|   28.501ns|
|Mean                |     2.163ns|    3.100ns|      3.888ns|    4.273ns|
|Factor of sums      |       1.000|      1.433|        1.798|      1.975|
|P1 of factors       |       1.000|      1.426|        1.777|      1.886|
|P5 of factors       |       1.000|      1.432|        1.799|      1.982|
|P10 of factors      |       1.000|      1.433|        1.802|      1.985|
|P25 of factors      |       1.000|      1.435|        1.804|      1.987|
|P50 of factors      |       1.000|      1.436|        1.806|      1.988|
|P75 of factors      |       1.000|      1.437|        1.807|      1.989|
|P90 of factors      |       1.000|      1.438|        1.809|      1.990|
|P95 of factors      |       1.000|      1.439|        1.810|      1.992|
|P99 of factors      |       1.000|      1.472|        1.817|      2.000|

|get-password-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:-------------------|-----------:|----------:|------------:|----------:|
|Sum                 |   325.135µs|  404.038µs|    429.418µs|  492.829µs|
|Min                 |     0.802ns|    2.098ns|      1.104ns|    0.804ns|
|Max                 |    16.536ns|   18.012ns|     21.464ns|   28.608ns|
|Mean                |     3.250ns|    4.039ns|      4.293ns|    4.927ns|
|Factor of sums      |       1.000|      1.243|        1.321|      1.516|
|P1 of factors       |       1.000|      1.233|        1.317|      0.995|
|P5 of factors       |       1.000|      1.235|        1.320|      1.529|
|P10 of factors      |       1.000|      1.236|        1.321|      1.538|
|P25 of factors      |       1.000|      1.237|        1.321|      1.539|
|P50 of factors      |       1.000|      1.239|        1.322|      1.540|
|P75 of factors      |       1.000|      1.240|        1.323|      1.541|
|P90 of factors      |       1.000|      1.242|        1.324|      1.542|
|P95 of factors      |       1.000|      1.244|        1.324|      1.542|
|P99 of factors      |       1.000|      1.366|        1.336|      1.543|

|get-host-top100 | BURL String| BURL Typed| Servo String| Servo Typed| Ada String|
|:---------------|-----------:|----------:|------------:|-----------:|----------:|
|Sum             |   239.244µs|  949.891µs|    308.157µs|   845.763µs|  411.501µs|
|Min             |     0.774ns|    1.735ns|      0.776ns|     2.412ns|    0.774ns|
|Max             |    14.588ns|   31.040ns|     16.658ns|    33.141ns|   27.592ns|
|Mean            |     2.392ns|    9.496ns|      3.081ns|     8.455ns|    4.114ns|
|Factor of sums  |       1.000|      3.970|        1.288|       3.535|      1.720|
|P1 of factors   |       1.000|      3.843|        1.244|       3.416|      1.661|
|P5 of factors   |       1.000|      3.920|        1.269|       3.485|      1.691|
|P10 of factors  |       1.000|      3.982|        1.285|       3.545|      1.719|
|P25 of factors  |       1.000|      3.987|        1.287|       3.549|      1.721|
|P50 of factors  |       1.000|      3.989|        1.288|       3.551|      1.722|
|P75 of factors  |       1.000|      3.990|        1.288|       3.552|      1.723|
|P90 of factors  |       1.000|      3.992|        1.289|       3.553|      1.725|
|P95 of factors  |       1.000|      3.992|        1.290|       3.554|      1.725|
|P99 of factors  |       1.000|      3.999|        1.334|       3.566|      1.781|

|get-path-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:---------------|-----------:|----------:|------------:|----------:|
|Sum             |   212.676µs|  968.427µs|    386.125µs|  524.236µs|
|Min             |     0.773ns|    2.022ns|      0.775ns|    0.774ns|
|Max             |    15.114ns|   19.030ns|     19.737ns|   33.502ns|
|Mean            |     2.126ns|    9.681ns|      3.860ns|    5.241ns|
|Factor of sums  |       1.000|      4.554|        1.816|      2.465|
|P1 of factors   |       1.000|      2.787|        1.541|      2.085|
|P5 of factors   |       1.000|      4.172|        1.649|      2.320|
|P10 of factors  |       1.000|      4.616|        1.820|      2.323|
|P25 of factors  |       1.000|      4.631|        1.825|      2.331|
|P50 of factors  |       1.000|      4.634|        1.826|      2.475|
|P75 of factors  |       1.000|      4.637|        1.828|      2.649|
|P90 of factors  |       1.000|      4.640|        1.830|      2.653|
|P95 of factors  |       1.000|      4.642|        1.833|      2.654|
|P99 of factors  |       1.000|      4.652|        2.157|      2.745|

|get-query-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:----------------|-----------:|----------:|------------:|----------:|
|Sum              |   235.605µs|  822.830µs|    255.512µs|  429.628µs|
|Min              |     1.067ns|    1.776ns|      1.065ns|    0.776ns|
|Max              |    14.685ns|   21.796ns|     18.084ns|   27.002ns|
|Mean             |     2.355ns|    8.226ns|      2.554ns|    4.295ns|
|Factor of sums   |       1.000|      3.492|        1.084|      1.824|
|P1 of factors    |       1.000|      2.111|        0.948|      1.358|
|P5 of factors    |       1.000|      3.293|        0.968|      1.652|
|P10 of factors   |       1.000|      3.376|        0.995|      1.692|
|P25 of factors   |       1.000|      3.403|        1.000|      1.706|
|P50 of factors   |       1.000|      3.406|        1.001|      1.708|
|P75 of factors   |       1.000|      3.412|        1.003|      1.711|
|P90 of factors   |       1.000|      4.062|        1.415|      2.342|
|P95 of factors   |       1.000|      4.067|        1.417|      2.345|
|P99 of factors   |       1.000|      4.074|        1.428|      2.349|

|get-fragment-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:-------------------|-----------:|----------:|------------:|----------:|
|Sum                 |   219.763µs|  362.949µs|    288.372µs|  433.117µs|
|Min                 |     1.102ns|    2.094ns|      1.103ns|    0.804ns|
|Max                 |    18.106ns|   16.812ns|     15.770ns|   28.941ns|
|Mean                |     2.197ns|    3.628ns|      2.883ns|    4.330ns|
|Factor of sums      |       1.000|      1.652|        1.312|      1.971|
|P1 of factors       |       1.000|      1.574|        0.988|      1.448|
|P5 of factors       |       1.000|      1.651|        1.322|      1.978|
|P10 of factors      |       1.000|      1.652|        1.323|      1.980|
|P25 of factors      |       1.000|      1.654|        1.325|      1.983|
|P50 of factors      |       1.000|      1.655|        1.326|      1.984|
|P75 of factors      |       1.000|      1.657|        1.328|      1.986|
|P90 of factors      |       1.000|      1.659|        1.329|      1.989|
|P95 of factors      |       1.000|      1.660|        1.330|      1.991|
|P99 of factors      |       1.000|      1.665|        1.332|      2.640|

## IDNA

|domain-to-ascii |      BURL|     Servo|       Ada|
|:---------------|---------:|---------:|---------:|
|Sum             |  52.133µs|  84.319µs|  80.871µs|
|Min             |  16.626ns|  16.321ns|  10.079ns|
|Max             |   1.940µs|   2.172µs|   8.260µs|
|Mean            | 233.782ns| 378.113ns| 362.651ns|
|Factor of sums  |     1.000|     1.617|     1.551|
|P1 of factors   |     1.000|     0.400|     0.337|
|P5 of factors   |     1.000|     0.705|     0.686|
|P10 of factors  |     1.000|     0.770|     1.065|
|P25 of factors  |     1.000|     0.865|     1.214|
|P50 of factors  |     1.000|     2.850|     1.296|
|P75 of factors  |     1.000|    12.765|     1.560|
|P90 of factors  |     1.000|    20.198|     1.809|
|P95 of factors  |     1.000|    22.444|     2.022|
|P99 of factors  |     1.000|    28.635|     3.128|

|ascii-to-ascii |      BURL|     Servo|      Ada|
|:--------------|---------:|---------:|--------:|
|Sum            |   3.075µs|  41.734µs|  3.537µs|
|Min            |  16.634ns|  16.322ns|  9.778ns|
|Max            | 152.144ns|   2.016µs| 74.167ns|
|Mean           |  25.207ns| 342.083ns| 28.995ns|
|Factor of sums |     1.000|    13.571|    1.150|
|P1 of factors  |     1.000|     0.982|    0.487|
|P5 of factors  |     1.000|     1.226|    0.680|
|P10 of factors |     1.000|     3.123|    0.942|
|P25 of factors |     1.000|     6.800|    1.236|
|P50 of factors |     1.000|    12.157|    1.294|
|P75 of factors |     1.000|    17.590|    1.399|
|P90 of factors |     1.000|    22.304|    1.616|
|P95 of factors |     1.000|    24.943|    1.665|
|P99 of factors |     1.000|    35.459|    1.699|

|unicode-to-ascii |      BURL|     Servo|       Ada|
|:----------------|---------:|---------:|---------:|
|Sum              |  49.019µs|  42.846µs|  77.924µs|
|Min              | 113.802ns|  73.783ns|  59.493ns|
|Max              |   1.922µs|   2.140µs|   8.232µs|
|Mean             | 485.336ns| 424.213ns| 771.523ns|
|Factor of sums   |     1.000|     0.874|     1.590|
|P1 of factors    |     1.000|     0.356|     0.287|
|P5 of factors    |     1.000|     0.591|     0.562|
|P10 of factors   |     1.000|     0.684|     1.098|
|P25 of factors   |     1.000|     0.793|     1.161|
|P50 of factors   |     1.000|     0.852|     1.327|
|P75 of factors   |     1.000|     0.927|     1.745|
|P90 of factors   |     1.000|     1.038|     2.099|
|P95 of factors   |     1.000|     1.078|     2.426|
|P99 of factors   |     1.000|     1.277|     6.727|

|domain-to-unicode |      BURL|     Servo|       Ada|
|:-----------------|---------:|---------:|---------:|
|Sum               |  72.067µs|  81.422µs|  92.465µs|
|Min               |  33.319ns|  20.213ns|  11.173ns|
|Max               |   1.718µs|   2.197µs|   3.602µs|
|Mean              | 323.169ns| 365.120ns| 414.642ns|
|Factor of sums    |     1.000|     1.130|     1.283|
|P1 of factors     |     1.000|     0.751|     0.376|
|P5 of factors     |     1.000|     0.826|     0.613|
|P10 of factors    |     1.000|     0.862|     0.679|
|P25 of factors    |     1.000|     0.939|     0.775|
|P50 of factors    |     1.000|     1.027|     0.945|
|P75 of factors    |     1.000|     1.197|     1.451|
|P90 of factors    |     1.000|     2.202|     1.705|
|P95 of factors    |     1.000|     2.798|     1.945|
|P99 of factors    |     1.000|     4.452|     3.329|

|ascii-to-unicode |      BURL|     Servo|       Ada|
|:----------------|---------:|---------:|---------:|
|Sum              |  45.860µs|  49.939µs|  71.248µs|
|Min              |  33.165ns|  19.617ns|  10.785ns|
|Max              |   1.702µs|   2.102µs|   3.603µs|
|Mean             | 375.898ns| 409.335ns| 584.003ns|
|Factor of sums   |     1.000|     1.089|     1.554|
|P1 of factors    |     1.000|     0.752|     0.461|
|P5 of factors    |     1.000|     0.799|     0.536|
|P10 of factors   |     1.000|     0.841|     0.678|
|P25 of factors   |     1.000|     0.883|     1.091|
|P50 of factors   |     1.000|     0.957|     1.399|
|P75 of factors   |     1.000|     1.078|     1.663|
|P90 of factors   |     1.000|     2.683|     1.948|
|P95 of factors   |     1.000|     3.103|     2.229|
|P99 of factors   |     1.000|     6.563|     4.629|

|unicode-to-unicode |      BURL|     Servo|       Ada|
|:------------------|---------:|---------:|---------:|
|Sum                |  25.571µs|  30.855µs|  21.227µs|
|Min                | 101.197ns| 125.857ns|  96.872ns|
|Max                |   1.000µs|   2.064µs| 959.459ns|
|Mean               | 253.182ns| 305.494ns| 210.173ns|
|Factor of sums     |     1.000|     1.207|     0.830|
|P1 of factors      |     1.000|     0.886|     0.608|
|P5 of factors      |     1.000|     0.940|     0.644|
|P10 of factors     |     1.000|     1.000|     0.687|
|P25 of factors     |     1.000|     1.041|     0.756|
|P50 of factors     |     1.000|     1.122|     0.827|
|P75 of factors     |     1.000|     1.257|     0.930|
|P90 of factors     |     1.000|     1.400|     0.985|
|P95 of factors     |     1.000|     1.503|     1.162|
|P99 of factors     |     1.000|     1.795|     1.424|

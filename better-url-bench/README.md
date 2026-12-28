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

## Parse/Join Without PSL

|parse-top100-without-psl |     BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:------------------------|--------:|---------:|---------:|---------:|---------:|---------:|
|Sum                      |  9.143ms|   7.417ms|  57.651ms|  58.128ms|  10.873ms|  12.075ms|
|Min                      | 16.190ns|  10.419ns|  20.791ns|  21.899ns|  49.012ns|  50.118ns|
|Max                      |  1.483µs| 294.616ns|   6.898µs|   6.902µs|   2.897µs|   2.898µs|
|Mean                     | 91.406ns|  74.144ns| 576.334ns| 581.101ns| 108.699ns| 120.709ns|
|Factor of sums           |    1.000|     0.811|     6.305|     6.357|     1.189|     1.321|
|P1 of factors            |    1.000|     0.209|     2.588|     2.615|     0.613|     0.694|
|P5 of factors            |    1.000|     0.766|     3.919|     3.979|     0.958|     1.065|
|P10 of factors           |    1.000|     0.806|     4.298|     4.355|     1.063|     1.195|
|P25 of factors           |    1.000|     0.814|     5.019|     5.074|     1.144|     1.285|
|P50 of factors           |    1.000|     0.823|     5.847|     5.902|     1.195|     1.335|
|P75 of factors           |    1.000|     0.844|     6.956|     7.009|     1.243|     1.382|
|P90 of factors           |    1.000|     0.877|     8.806|     8.857|     1.304|     1.437|
|P95 of factors           |    1.000|     0.898|    10.626|    10.674|     1.346|     1.474|
|P99 of factors           |    1.000|     0.926|    13.508|    13.548|     2.215|     2.355|

|parse-wikipedia_100k-without-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:--------------------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                              |   8.403ms|   6.772ms|  42.529ms|  43.003ms|  11.436ms|  12.630ms|
|Min                              |  24.424ns|  11.486ns|  27.684ns|  28.789ns|  67.786ns|  68.888ns|
|Max                              | 385.766ns| 285.463ns|   3.475µs|   3.479µs| 586.762ns| 598.631ns|
|Mean                             |  84.027ns|  67.720ns| 425.285ns| 430.034ns| 114.356ns| 126.298ns|
|Factor of sums                   |     1.000|     0.806|     5.061|     5.118|     1.361|     1.503|
|P1 of factors                    |     1.000|     0.749|     4.121|     4.172|     1.054|     1.181|
|P5 of factors                    |     1.000|     0.793|     4.416|     4.469|     1.150|     1.291|
|P10 of factors                   |     1.000|     0.800|     4.589|     4.647|     1.173|     1.317|
|P25 of factors                   |     1.000|     0.807|     4.791|     4.850|     1.213|     1.360|
|P50 of factors                   |     1.000|     0.808|     5.021|     5.078|     1.238|     1.385|
|P75 of factors                   |     1.000|     0.810|     5.292|     5.349|     1.273|     1.418|
|P90 of factors                   |     1.000|     0.818|     5.664|     5.720|     1.345|     1.494|
|P95 of factors                   |     1.000|     0.827|     5.945|     6.000|     2.526|     2.652|
|P99 of factors                   |     1.000|     0.837|     6.536|     6.589|     2.619|     2.743|

|parse-reddit-without-psl |     BURL|    RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:------------------------|--------:|--------:|---------:|---------:|---------:|---------:|
|Sum                      | 90.374ms| 70.042ms| 458.919ms| 463.592ms| 106.939ms| 118.588ms|
|Min                      | 20.296ns| 11.084ns|  26.488ns|  27.551ns|  57.706ns|  58.809ns|
|Max                      |  7.489µs|  7.237µs|  51.990µs|  51.995µs|   3.965µs|   3.978µs|
|Mean                     | 90.374ns| 70.042ns| 458.919ns| 463.592ns| 106.939ns| 118.588ns|
|Factor of sums           |    1.000|    0.775|     5.078|     5.130|     1.183|     1.312|
|P1 of factors            |    1.000|    0.197|     2.010|     2.049|     0.615|     0.696|
|P5 of factors            |    1.000|    0.456|     2.624|     2.659|     0.906|     1.008|
|P10 of factors           |    1.000|    0.768|     3.543|     3.598|     1.020|     1.140|
|P25 of factors           |    1.000|    0.799|     4.135|     4.191|     1.088|     1.223|
|P50 of factors           |    1.000|    0.807|     4.932|     4.986|     1.157|     1.299|
|P75 of factors           |    1.000|    0.815|     5.854|     5.908|     1.215|     1.357|
|P90 of factors           |    1.000|    0.841|     7.022|     7.075|     1.295|     1.438|
|P95 of factors           |    1.000|    0.860|     7.477|     7.530|     2.694|     2.785|
|P99 of factors           |    1.000|    0.899|     8.419|     8.470|     3.905|     3.961|

|join-urltestdata-without-psl |      BURL|     Servo|       Ada|
|:----------------------------|---------:|---------:|---------:|
|Sum                          |   2.750ms|   5.115ms|   7.986ms|
|Min                          |  12.389ns|  17.741ns| 156.884ns|
|Max                          | 837.500ns|   1.308µs|   1.423µs|
|Mean                         | 147.950ns| 275.243ns| 429.692ns|
|Factor of sums               |     1.000|     1.860|     2.904|
|P1 of factors                |     1.000|     0.746|     1.133|
|P5 of factors                |     1.000|     0.980|     1.533|
|P10 of factors               |     1.000|     1.085|     2.012|
|P25 of factors               |     1.000|     1.331|     2.553|
|P50 of factors               |     1.000|     1.783|     3.163|
|P75 of factors               |     1.000|     2.296|     3.945|
|P90 of factors               |     1.000|     2.887|     5.383|
|P95 of factors               |     1.000|     3.539|    10.254|
|P99 of factors               |     1.000|     5.669|    15.811|

## Parse/Join With PSL

|parse-top100-with-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:---------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                   |  11.243ms|   9.157ms|  55.748ms|  58.040ms|  11.141ms|  14.445ms|
|Min                   |  16.133ns|  10.409ns|  20.800ns|  21.897ns|  50.331ns|  51.435ns|
|Max                   |   1.545µs| 407.619ns|   5.958µs|   5.981µs|   2.885µs|   2.886µs|
|Mean                  | 112.398ns|  91.545ns| 557.306ns| 580.219ns| 111.380ns| 144.406ns|
|Factor of sums        |     1.000|     0.814|     4.958|     5.162|     0.991|     1.285|
|P1 of factors         |     1.000|     0.188|     2.299|     2.427|     0.552|     0.748|
|P5 of factors         |     1.000|     0.775|     3.162|     3.390|     0.810|     1.062|
|P10 of factors        |     1.000|     0.805|     3.452|     3.676|     0.887|     1.184|
|P25 of factors        |     1.000|     0.820|     3.997|     4.208|     0.948|     1.257|
|P50 of factors        |     1.000|     0.831|     4.723|     4.932|     0.990|     1.301|
|P75 of factors        |     1.000|     0.840|     5.437|     5.643|     1.031|     1.337|
|P90 of factors        |     1.000|     0.863|     6.608|     6.810|     1.072|     1.372|
|P95 of factors        |     1.000|     0.890|     7.898|     8.091|     1.113|     1.401|
|P99 of factors        |     1.000|     0.925|    10.050|    10.227|     1.888|     2.189|

|parse-wikipedia_100k-with-psl |      BURL|     RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:-----------------------------|---------:|---------:|---------:|---------:|---------:|---------:|
|Sum                           |  10.263ms|   8.771ms|  42.004ms|  44.237ms|  11.606ms|  14.843ms|
|Min                           |  23.657ns|  11.486ns|  27.769ns|  28.866ns|  68.139ns|  69.237ns|
|Max                           | 521.397ns| 398.232ns|   3.069µs|   3.090µs| 600.275ns| 631.564ns|
|Mean                          | 102.634ns|  87.707ns| 420.035ns| 442.369ns| 116.065ns| 148.433ns|
|Factor of sums                |     1.000|     0.855|     4.093|     4.310|     1.131|     1.446|
|P1 of factors                 |     1.000|     0.769|     3.397|     3.594|     0.883|     1.164|
|P5 of factors                 |     1.000|     0.819|     3.623|     3.825|     0.939|     1.224|
|P10 of factors                |     1.000|     0.826|     3.774|     3.989|     0.971|     1.290|
|P25 of factors                |     1.000|     0.837|     3.869|     4.092|     0.999|     1.323|
|P50 of factors                |     1.000|     0.844|     4.038|     4.260|     1.031|     1.356|
|P75 of factors                |     1.000|     0.896|     4.285|     4.505|     1.062|     1.388|
|P90 of factors                |     1.000|     0.906|     4.574|     4.792|     1.104|     1.433|
|P95 of factors                |     1.000|     0.908|     4.747|     4.964|     2.134|     2.414|
|P99 of factors                |     1.000|     0.914|     5.121|     5.343|     2.206|     2.489|

|parse-reddit-with-psl |      BURL|    RBURL|     Servo|    Servo+|       Ada|      Ada+|
|:---------------------|---------:|--------:|---------:|---------:|---------:|---------:|
|Sum                   | 109.723ms| 87.816ms| 447.503ms| 469.997ms| 108.945ms| 140.864ms|
|Min                   |  20.455ns| 11.434ns|  26.904ns|  27.964ns|  58.836ns|  59.936ns|
|Max                   |   7.378µs|  7.000µs|  46.298µs|  46.321µs|   3.784µs|   3.818µs|
|Mean                  | 109.723ns| 87.816ns| 447.503ns| 469.997ns| 108.945ns| 140.864ns|
|Factor of sums        |     1.000|    0.800|     4.078|     4.283|     0.993|     1.284|
|P1 of factors         |     1.000|    0.179|     2.001|     2.085|     0.566|     0.759|
|P5 of factors         |     1.000|    0.472|     2.439|     2.503|     0.768|     1.013|
|P10 of factors        |     1.000|    0.741|     2.878|     3.086|     0.837|     1.105|
|P25 of factors        |     1.000|    0.818|     3.313|     3.535|     0.907|     1.210|
|P50 of factors        |     1.000|    0.836|     3.983|     4.193|     0.961|     1.278|
|P75 of factors        |     1.000|    0.850|     4.655|     4.869|     1.011|     1.332|
|P90 of factors        |     1.000|    0.870|     5.451|     5.666|     1.081|     1.404|
|P95 of factors        |     1.000|    0.890|     5.794|     6.008|     2.367|     2.616|
|P99 of factors        |     1.000|    0.925|     6.455|     6.660|     3.877|     3.928|

|join-urltestdata-with-psl |      BURL|     Servo|       Ada|
|:-------------------------|---------:|---------:|---------:|
|Sum                       |   2.776ms|   5.030ms|   7.921ms|
|Min                       |  10.822ns|  17.799ns| 154.874ns|
|Max                       | 842.266ns|   1.301µs|   1.424µs|
|Mean                      | 149.360ns| 270.647ns| 426.214ns|
|Factor of sums            |     1.000|     1.812|     2.854|
|P1 of factors             |     1.000|     0.734|     1.142|
|P5 of factors             |     1.000|     0.972|     1.493|
|P10 of factors            |     1.000|     1.071|     1.953|
|P25 of factors            |     1.000|     1.325|     2.455|
|P50 of factors            |     1.000|     1.752|     3.128|
|P75 of factors            |     1.000|     2.251|     3.943|
|P90 of factors            |     1.000|     2.800|     5.391|
|P95 of factors            |     1.000|     3.299|    10.821|
|P99 of factors            |     1.000|     5.602|    15.706|

## Get parts

|get-scheme-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:-----------------|-----------:|----------:|------------:|----------:|
|Sum               |    94.147µs|  262.109µs|    220.722µs|  402.520µs|
|Min               |     0.889ns|    1.502ns|      0.831ns|    0.832ns|
|Max               |     1.969ns|    4.802ns|      5.067ns|   32.202ns|
|Mean              |     0.941ns|    2.620ns|      2.207ns|    4.024ns|
|Factor of sums    |       1.000|      2.784|        2.344|      4.275|
|P1 of factors     |       1.000|      2.447|        2.298|      4.131|
|P5 of factors     |       1.000|      2.753|        2.305|      4.224|
|P10 of factors    |       1.000|      2.758|        2.307|      4.231|
|P25 of factors    |       1.000|      2.791|        2.336|      4.284|
|P50 of factors    |       1.000|      2.797|        2.341|      4.294|
|P75 of factors    |       1.000|      2.801|        2.344|      4.299|
|P90 of factors    |       1.000|      2.803|        2.345|      4.302|
|P95 of factors    |       1.000|      2.805|        2.347|      4.304|
|P99 of factors    |       1.000|      2.820|        2.540|      4.309|

|get-username-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:-------------------|-----------:|----------:|------------:|----------:|
|Sum                 |   226.560µs|  324.660µs|    406.962µs|  447.477µs|
|Min                 |     0.832ns|    1.523ns|      0.833ns|    0.833ns|
|Max                 |    15.679ns|   16.887ns|     17.916ns|   34.962ns|
|Mean                |     2.265ns|    3.246ns|      4.068ns|    4.473ns|
|Factor of sums      |       1.000|      1.433|        1.796|      1.975|
|P1 of factors       |       1.000|      1.425|        1.774|      1.873|
|P5 of factors       |       1.000|      1.431|        1.797|      1.980|
|P10 of factors      |       1.000|      1.432|        1.799|      1.983|
|P25 of factors      |       1.000|      1.434|        1.801|      1.984|
|P50 of factors      |       1.000|      1.435|        1.803|      1.986|
|P75 of factors      |       1.000|      1.436|        1.804|      1.988|
|P90 of factors      |       1.000|      1.437|        1.806|      1.989|
|P95 of factors      |       1.000|      1.438|        1.807|      1.990|
|P99 of factors      |       1.000|      1.474|        1.836|      1.993|

|get-password-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:-------------------|-----------:|----------:|------------:|----------:|
|Sum                 |   335.919µs|  417.725µs|    442.661µs|  495.116µs|
|Min                 |     0.804ns|    2.104ns|      1.108ns|    0.808ns|
|Max                 |    17.193ns|   21.899ns|     22.547ns|   29.617ns|
|Mean                |     3.358ns|    4.176ns|      4.425ns|    4.950ns|
|Factor of sums      |       1.000|      1.244|        1.318|      1.474|
|P1 of factors       |       1.000|      1.234|        1.315|      0.995|
|P5 of factors       |       1.000|      1.236|        1.318|      1.419|
|P10 of factors      |       1.000|      1.237|        1.319|      1.428|
|P25 of factors      |       1.000|      1.239|        1.320|      1.430|
|P50 of factors      |       1.000|      1.241|        1.320|      1.538|
|P75 of factors      |       1.000|      1.243|        1.321|      1.539|
|P90 of factors      |       1.000|      1.245|        1.322|      1.540|
|P95 of factors      |       1.000|      1.246|        1.322|      1.541|
|P99 of factors      |       1.000|      1.364|        1.333|      1.542|

|get-host-top100 | BURL String| BURL Typed| Servo String| Servo Typed| Ada String|
|:---------------|-----------:|----------:|------------:|-----------:|----------:|
|Sum             |   249.605µs|  990.482µs|    322.821µs|   883.046µs|  435.445µs|
|Min             |     0.801ns|    1.794ns|      0.802ns|     2.495ns|    0.802ns|
|Max             |    15.169ns|   32.111ns|     17.260ns|    29.321ns|   29.608ns|
|Mean            |     2.495ns|    9.902ns|      3.227ns|     8.828ns|    4.353ns|
|Factor of sums  |       1.000|      3.968|        1.293|       3.538|      1.745|
|P1 of factors   |       1.000|      2.890|        1.282|       3.312|      1.706|
|P5 of factors   |       1.000|      3.981|        1.286|       3.543|      1.716|
|P10 of factors  |       1.000|      3.984|        1.287|       3.545|      1.717|
|P25 of factors  |       1.000|      3.987|        1.288|       3.548|      1.718|
|P50 of factors  |       1.000|      3.990|        1.289|       3.550|      1.720|
|P75 of factors  |       1.000|      3.992|        1.290|       3.553|      1.721|
|P90 of factors  |       1.000|      3.994|        1.291|       3.554|      1.725|
|P95 of factors  |       1.000|      3.995|        1.292|       3.555|      1.967|
|P99 of factors  |       1.000|      4.000|        1.556|       3.563|      1.972|

|get-path-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:---------------|-----------:|----------:|------------:|----------:|
|Sum             |   222.819µs|    1.012ms|    403.507µs|  542.970µs|
|Min             |     0.829ns|    2.165ns|      0.830ns|    0.832ns|
|Max             |    17.524ns|   23.183ns|     19.934ns|   35.167ns|
|Mean            |     2.228ns|   10.114ns|      4.034ns|    5.428ns|
|Factor of sums  |       1.000|      4.540|        1.811|      2.437|
|P1 of factors   |       1.000|      2.775|        1.535|      2.205|
|P5 of factors   |       1.000|      4.161|        1.774|      2.319|
|P10 of factors  |       1.000|      4.619|        1.820|      2.323|
|P25 of factors  |       1.000|      4.627|        1.823|      2.341|
|P50 of factors  |       1.000|      4.631|        1.825|      2.477|
|P75 of factors  |       1.000|      4.634|        1.827|      2.484|
|P90 of factors  |       1.000|      4.637|        1.829|      2.487|
|P95 of factors  |       1.000|      4.639|        1.831|      2.491|
|P99 of factors  |       1.000|      4.649|        2.155|      2.812|

|get-query-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:----------------|-----------:|----------:|------------:|----------:|
|Sum              |   244.127µs|  893.163µs|    266.164µs|  448.228µs|
|Min              |     1.101ns|    1.823ns|      1.068ns|    0.775ns|
|Max              |    18.761ns|   23.059ns|     18.719ns|   33.162ns|
|Mean             |     2.441ns|    8.929ns|      2.661ns|    4.481ns|
|Factor of sums   |       1.000|      3.659|        1.090|      1.836|
|P1 of factors    |       1.000|      2.220|        0.993|      1.650|
|P5 of factors    |       1.000|      3.543|        0.999|      1.705|
|P10 of factors   |       1.000|      3.547|        1.000|      1.707|
|P25 of factors   |       1.000|      3.550|        1.001|      1.709|
|P50 of factors   |       1.000|      3.552|        1.002|      1.710|
|P75 of factors   |       1.000|      3.556|        1.004|      1.713|
|P90 of factors   |       1.000|      4.218|        1.417|      2.344|
|P95 of factors   |       1.000|      4.221|        1.418|      2.346|
|P99 of factors   |       1.000|      4.227|        1.423|      2.350|

|get-fragment-top100 | BURL String| BURL Typed| Servo String| Ada String|
|:-------------------|-----------:|----------:|------------:|----------:|
|Sum                 |   225.340µs|  372.802µs|    297.244µs|  447.013µs|
|Min                 |     1.143ns|    2.168ns|      1.142ns|    0.829ns|
|Max                 |    19.726ns|   20.534ns|     19.516ns|   34.355ns|
|Mean                |     2.253ns|    3.727ns|      2.972ns|    4.469ns|
|Factor of sums      |       1.000|      1.654|        1.319|      1.984|
|P1 of factors       |       1.000|      1.645|        1.311|      1.963|
|P5 of factors       |       1.000|      1.653|        1.322|      1.980|
|P10 of factors      |       1.000|      1.654|        1.322|      1.981|
|P25 of factors      |       1.000|      1.655|        1.324|      1.983|
|P50 of factors      |       1.000|      1.657|        1.325|      1.985|
|P75 of factors      |       1.000|      1.659|        1.327|      1.987|
|P90 of factors      |       1.000|      1.661|        1.328|      1.990|
|P95 of factors      |       1.000|      1.662|        1.329|      1.991|
|P99 of factors      |       1.000|      1.665|        1.333|      2.642|

## IDNA

|domain-to-ascii |      BURL|     Servo|       Ada|
|:---------------|---------:|---------:|---------:|
|Sum             |  53.572µs|  87.460µs|  84.138µs|
|Min             |  17.222ns|  16.914ns|  10.451ns|
|Max             |   2.072µs|   2.297µs|   8.857µs|
|Mean            | 240.234ns| 392.195ns| 377.300ns|
|Factor of sums  |     1.000|     1.633|     1.571|
|P1 of factors   |     1.000|     0.377|     0.333|
|P5 of factors   |     1.000|     0.710|     0.702|
|P10 of factors  |     1.000|     0.776|     1.054|
|P25 of factors  |     1.000|     0.870|     1.207|
|P50 of factors  |     1.000|     2.858|     1.296|
|P75 of factors  |     1.000|    12.582|     1.562|
|P90 of factors  |     1.000|    20.268|     1.894|
|P95 of factors  |     1.000|    22.467|     2.088|
|P99 of factors  |     1.000|    28.750|     3.073|

|ascii-to-ascii |      BURL|     Servo|      Ada|
|:--------------|---------:|---------:|--------:|
|Sum            |   3.205µs|  43.372µs|  3.728µs|
|Min            |  17.244ns|  17.277ns| 10.430ns|
|Max            | 156.483ns|   2.101µs| 77.154ns|
|Mean           |  26.268ns| 355.508ns| 30.560ns|
|Factor of sums |     1.000|    13.534|    1.163|
|P1 of factors  |     1.000|     1.002|    0.493|
|P5 of factors  |     1.000|     1.248|    0.698|
|P10 of factors |     1.000|     3.117|    0.963|
|P25 of factors |     1.000|     6.875|    1.212|
|P50 of factors |     1.000|    12.078|    1.308|
|P75 of factors |     1.000|    17.309|    1.420|
|P90 of factors |     1.000|    21.505|    1.638|
|P95 of factors |     1.000|    26.640|    1.685|
|P99 of factors |     1.000|    34.412|    1.749|

|unicode-to-ascii |      BURL|     Servo|       Ada|
|:----------------|---------:|---------:|---------:|
|Sum              |  51.789µs|  44.083µs|  79.950µs|
|Min              | 127.515ns|  76.659ns|  62.924ns|
|Max              |   2.109µs|   2.211µs|   8.469µs|
|Mean             | 512.766ns| 436.467ns| 791.582ns|
|Factor of sums   |     1.000|     0.851|     1.544|
|P1 of factors    |     1.000|     0.333|     0.278|
|P5 of factors    |     1.000|     0.563|     0.520|
|P10 of factors   |     1.000|     0.652|     1.038|
|P25 of factors   |     1.000|     0.762|     1.138|
|P50 of factors   |     1.000|     0.825|     1.280|
|P75 of factors   |     1.000|     0.926|     1.746|
|P90 of factors   |     1.000|     1.001|     2.076|
|P95 of factors   |     1.000|     1.078|     2.401|
|P99 of factors   |     1.000|     1.276|     6.526|

|domain-to-unicode |      BURL|     Servo|       Ada|
|:-----------------|---------:|---------:|---------:|
|Sum               |  74.571µs|  84.447µs|  95.745µs|
|Min               |  34.438ns|  20.176ns|  11.157ns|
|Max               |   1.746µs|   2.194µs|   3.721µs|
|Mean              | 334.400ns| 378.685ns| 429.350ns|
|Factor of sums    |     1.000|     1.132|     1.284|
|P1 of factors     |     1.000|     0.723|     0.451|
|P5 of factors     |     1.000|     0.826|     0.621|
|P10 of factors    |     1.000|     0.865|     0.678|
|P25 of factors    |     1.000|     0.942|     0.791|
|P50 of factors    |     1.000|     1.042|     0.953|
|P75 of factors    |     1.000|     1.241|     1.444|
|P90 of factors    |     1.000|     2.205|     1.699|
|P95 of factors    |     1.000|     2.829|     1.928|
|P99 of factors    |     1.000|     4.715|     3.281|

|ascii-to-unicode |      BURL|     Servo|       Ada|
|:----------------|---------:|---------:|---------:|
|Sum              |  48.243µs|  52.737µs|  74.706µs|
|Min              |  35.574ns|  21.344ns|  11.606ns|
|Max              |   1.815µs|   2.265µs|   3.726µs|
|Mean             | 395.438ns| 432.274ns| 612.345ns|
|Factor of sums   |     1.000|     1.093|     1.549|
|P1 of factors    |     1.000|     0.780|     0.460|
|P5 of factors    |     1.000|     0.795|     0.540|
|P10 of factors   |     1.000|     0.837|     0.686|
|P25 of factors   |     1.000|     0.887|     1.083|
|P50 of factors   |     1.000|     0.955|     1.396|
|P75 of factors   |     1.000|     1.065|     1.666|
|P90 of factors   |     1.000|     2.797|     1.907|
|P95 of factors   |     1.000|     2.875|     2.057|
|P99 of factors   |     1.000|     6.583|     4.454|

|unicode-to-unicode |      BURL|     Servo|       Ada|
|:------------------|---------:|---------:|---------:|
|Sum                |  27.171µs|  32.711µs|  22.238µs|
|Min                | 105.555ns| 134.007ns| 103.419ns|
|Max                |   1.047µs|   2.138µs| 994.973ns|
|Mean               | 269.017ns| 323.869ns| 220.178ns|
|Factor of sums     |     1.000|     1.204|     0.818|
|P1 of factors      |     1.000|     0.857|     0.372|
|P5 of factors      |     1.000|     0.948|     0.640|
|P10 of factors     |     1.000|     0.994|     0.696|
|P25 of factors     |     1.000|     1.058|     0.741|
|P50 of factors     |     1.000|     1.140|     0.821|
|P75 of factors     |     1.000|     1.268|     0.932|
|P90 of factors     |     1.000|     1.434|     0.977|
|P95 of factors     |     1.000|     1.492|     1.119|
|P99 of factors     |     1.000|     1.810|     1.432|

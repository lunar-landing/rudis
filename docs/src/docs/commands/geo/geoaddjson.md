# GEOADDJSON

Adds a geographic point to the geo set stored at key, from a GeoJSON
`Feature` string. The feature must use `Point` geometry; the member name is
taken from the feature's `name` property, falling back to `"unknown"` when
absent. Extra properties are kept alongside the point.

If the key does not exist, an empty geo set is created before the
operation.

## Syntax

```
GEOADDJSON key <geojson_feature_string>
```

## Return

Integer reply: The number of points added to the geo set.

An error is returned when the string is not valid GeoJSON or the geometry
is not a `Point`.

## Examples

```
redis> GEOADDJSON places '{"type":"Feature","geometry":{"type":"Point","coordinates":[116.3974,39.9093]},"properties":{"name":"Beijing"}}'
(integer) 1
redis> GEOPOS places "Beijing"
1) 1) "116.39740000000000261"
   2) "39.90930000000000166"
```

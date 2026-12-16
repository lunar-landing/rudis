# GEOADDJSON

从 GeoJSON `Feature` 字符串向键对应的地理集合中添加地理点。Feature 必
须使用 `Point` 几何类型；成员名取自 Feature 的 `name` 属性，缺失时使用
`"unknown"`。其余属性会随点一并保存。

如果键不存在，会先创建一个空的地理集合再执行操作。

## Syntax

```
GEOADDJSON key <geojson_feature_string>
```

## Return

Integer reply: 添加到地理集合中的点的数量。

当字符串不是合法的 GeoJSON，或几何类型不是 `Point` 时返回错误。

## Examples

```
redis> GEOADDJSON places '{"type":"Feature","geometry":{"type":"Point","coordinates":[116.3974,39.9093]},"properties":{"name":"北京"}}'
(integer) 1
redis> GEOPOS places "北京"
1) 1) "116.39740000000000261"
   2) "39.90930000000000166"
```

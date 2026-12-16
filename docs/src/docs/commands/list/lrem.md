# LREM

Removes elements equal to the given value from the list stored at key. The
`count` argument controls how many elements are removed and from which
direction:

- `count > 0`: search from head to tail and remove up to `count` occurrences
- `count < 0`: search from tail to head and remove up to `|count|`
  occurrences
- `count = 0`: remove all occurrences

If the list becomes empty after removal, the key is deleted.

## Syntax

```
LREM key count value
```

## Return

Integer reply: The number of elements removed.

## Examples

```
redis> RPUSH mylist "hello" "world" "hello" "foo" "hello"
(integer) 5
redis> LREM mylist -2 "hello"
(integer) 2
redis> LRANGE mylist 0 -1
1) "hello"
2) "world"
3) "foo"
redis> LREM mylist 0 "hello"
(integer) 1
redis> LRANGE mylist 0 -1
1) "world"
2) "foo"
```

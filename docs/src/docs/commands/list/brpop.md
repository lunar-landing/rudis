# BRPOP

BRPOP is the blocking version of RPOP. It pops the last element from the
first non-empty list among the given keys, checking keys in the order they
are given. When all lists are empty, the connection blocks and waits until
another client pushes an element to one of the keys or the timeout expires.

- `timeout` is the maximum number of seconds to block, where `0` means block
  indefinitely
- The reply is a two-element array containing the key name and the popped
  element
- If the timeout expires, a null reply is returned

## Syntax

```
BRPOP key [key ...] timeout
```

## Return

Array reply: A two-element array with the key name and the popped element,
or a null reply when the timeout expires.

## Examples

```
redis> RPUSH mylist "a" "b" "c"
(integer) 3
redis> BRPOP mylist 1
1) "mylist"
2) "c"
redis> EXISTS mylist2
(integer) 0
redis> BRPOP mylist2 1
(nil)
```

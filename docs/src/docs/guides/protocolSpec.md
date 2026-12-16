---
title: Protocol Spec
titleTemplate: Guides
description: The Rudis server communication protocol specification
---

# Protocol Spec

## Network layer

A client connects to a Rudis server by creating a TCP connection to its
port (the default is 6379).

While RESP is technically not TCP-specific, in the context of Rudis the
protocol is used exclusively with TCP connections (or equivalent
stream-oriented connections such as Unix sockets).

## RESP protocol description

RESP (REdis Serialization Protocol) is the standard protocol used for
communication between the Rudis server and clients.

### Simple strings

Simple strings are encoded as a plus (`+`) character followed by a string.
The string must not contain a CR (`\r`) or LF (`\n`) character and is
terminated by CRLF (i.e. `\r\n`).

Simple strings transmit short, non-binary strings with minimal overhead.
For example, many Rudis commands reply with just "OK" on success. The
encoding of this simple string is the following 5 bytes:

```
+OK\r\n
```

When Rudis replies with a simple string, a client library should return to
the caller a string value composed of the first character after the `+` up
to the end of the string, excluding the final CRLF bytes.

To send binary strings, use bulk strings instead.

### Errors

Errors resemble simple strings, but the first character is a minus (`-`)
instead of a plus. The format of an error is:

```
-ERR unknown command 'foobar'\r\n
```

A client library should surface errors to the user instead of treating them
like ordinary string values.

### Integers

Integers are encoded as a colon (`:`) character followed by a number and a
final CRLF. For example:

```
:1000\r\n
```

### Bulk strings

Bulk strings represent binary-safe strings up to 512 MB in length. They are
encoded as a dollar sign (`$`) followed by the number of bytes in the string
(the prefix length), then CRLF, then the actual data, and a final CRLF.

For example, the string "hello" is encoded as:

```
$5\r\nhello\r\n
```

An empty string is encoded as:

```
$0\r\n\r\n
```

RESP also has a special bulk string format for representing NULL values. In
this special format the length is `-1` and there is no data and no final
CRLF:

```
$-1\r\n
```

### Arrays

Arrays are encoded as an asterisk (`*`) followed by the number of elements
in the array, then CRLF, then the RESP encoding of each element.

For example, an array of three elements ["foo", "bar", "Hello"] is encoded
as:

```
*3\r\n$3\r\nfoo\r\n$3\r\nbar\r\n$5\r\nHello\r\n
```

Arrays can contain mixed types. For example, an array containing a simple
string, an integer and another array is encoded as:

```
*3\r\n+foo\r\n:1000\r\n*2\r\n$3\r\nbar\r\n$5\r\nHello\r\n
```

An empty array is encoded as:

```
*0\r\n
```

RESP also allows elements of an array to be NULL, using the special bulk
string NULL form (`$-1`):

```
*3\r\n$3\r\nfoo\r\n$-1\r\n$3\r\nbar\r\n
```

### Nil arrays

In some cases the server needs to return the concept of a NULL array. This
is encoded with a special format where the element count is `-1`:

```
*-1\r\n
```

## Sticky command handling

When a client connects to a Rudis server with the redis-rs client library,
the library immediately sends two `CLIENT` commands after the connection is
established:

```
CLIENT SETINFO LIB-NAME redis-rs
CLIENT SETINFO LIB-VER 1.0.0-rc.4
```

These two commands can arrive in the same TCP packet, forming so-called
"sticky commands". The Rudis server is specifically designed to handle this
case correctly, making sure every command gets a proper response and the
client does not time out waiting for a reply.

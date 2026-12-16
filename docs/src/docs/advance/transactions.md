---
title: Transactions
titleTemplate: Advanced
description: Rudis transaction support
---

# Transactions

Rudis supports Redis-style transactions, which allow multiple commands to be
grouped and executed together, ensuring that they are applied either entirely
or not at all. Transactions provide a mechanism for composing multiple
operations into a single unit of work, guaranteeing atomicity and consistency.

Transactions are an important concept in database systems: a series of
operations is treated as an indivisible unit. In Rudis, transactions help you
keep related operations complete and consistent, avoiding data inconsistency
caused by partially applied changes.

## Transaction commands

Rudis provides the following transaction commands:

### MULTI

Marks the start of a transaction. After a client sends `MULTI`, Rudis marks
that client as being in a transaction state. In this state, all commands
except `EXEC` and `DISCARD` are not executed immediately — they are placed
into the transaction queue and wait for execution.

### EXEC

Executes all commands queued in the transaction. When a client sends `EXEC`,
Rudis runs every command in the queue in order and returns each command's
result as an array to the client.

### DISCARD

Cancels the transaction and flushes the queue. When a client sends `DISCARD`,
Rudis clears the transaction queue and takes the client out of the
transaction state.

DISCARD offers a clean way to abandon the current transaction, whether the
business logic changed or an error condition appeared.

## Example

The following example shows a basic transaction:

```
127.0.0.1:6379> MULTI
OK
127.0.0.1:6379> SET key1 value1
QUEUED
127.0.0.1:6379> GET key1
QUEUED
127.0.0.1:6379> EXEC
1) OK
2) "value1"
```

The client starts the transaction with `MULTI`, then sends `SET` and `GET`.
Both commands are queued instead of being executed. Finally, `EXEC` runs the
whole queue and returns the results in order.

From this example you can see the basic transaction flow. In real
applications you can group more complex operations into a transaction to keep
your data consistent.

## Transaction behavior

Rudis transactions follow these rules:

1. The client sends `MULTI` to start a transaction
2. Inside a transaction, every command except `EXEC` and `DISCARD` is queued
   rather than executed immediately
3. The client sends `EXEC` to run all commands in the queue
4. The client sends `DISCARD` to cancel the transaction, flushing the queue
   and leaving the transaction state

## Error handling

Rudis transactions have the following error-handling behavior:

- Running `EXEC` or `DISCARD` outside a transaction returns an error
- Transaction commands (MULTI, EXEC, DISCARD) cannot be nested inside a
  transaction
- A failing command inside a transaction does not affect the execution of
  the other queued commands

Understanding this behavior helps you design and debug transaction-based
applications. Reasonable error handling makes your system more robust,
especially for complex business logic.

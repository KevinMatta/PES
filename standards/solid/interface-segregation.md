+++
id = "PES-SOLID-004"
name = "Interface Segregation"
category = "solid"
level = "recommended"
layer = "design"
summary = "Keep interfaces small and shaped by the needs of their clients."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
Clients should not depend on methods they do not use. Fat interfaces force needless implementations, mocks and recompiles. Let consumers define the narrow shape they need.

## Correct
```ts
interface OrderReader { get(id: string): Promise<Order> }
interface OrderWriter { save(o: Order): Promise<void> }
```

## Incorrect
```ts
interface OrderRepository {   // 15 methods; most consumers use one
  get(...): ...; save(...): ...; archive(...): ...; export(...): ...; /* ... */
}
```

## Enforcement
Design review. Many members on one interface or many empty or throwing implementations are the signal.

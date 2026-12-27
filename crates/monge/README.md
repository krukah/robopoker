# monge

The traits of an optimal transport problem, whose cost is the Earth Mover's Distance (Wasserstein-1) between two discrete distributions. The crate holds no solver: [`lloyd`](../lloyd) implements `Coupling` as `Sinkhorn` and `Heuristic`.

```mermaid
flowchart LR
    Support["Support<br/>the points, e.g. usize"]
    Density["Density<br/>weights over a Support"]
    Measure["Measure of X, Y<br/>distance(x, y) to f32"]
    Coupling["Coupling of X, Y, M, P, Q<br/>transport plan: minimize, flow"]
    EMD(["cost<br/>Earth Mover's Distance"])
    Support --> Density
    Support --> Measure
    Density -->|"P over X, Q over Y"| Coupling
    Measure -->|ground metric| Coupling
    Coupling --> EMD
```

`cost` is the optimum only after `minimize` has run. `Density` is implemented for `BTreeMap`, `HashMap` and `Vec` of pairs.

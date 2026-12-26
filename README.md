# Mini-Qdrant (Mini Vector DB in Rust)

Motor de búsqueda vectorial escrito desde cero en **Rust**, diseñado con un enfoque orientado a datos (memoria contigua, sin punteros enredados) y validado en cada etapa mediante benchmarks reproducibles de latencia, QPS y Recall@10.

## Estado del proyecto

- Almacenamiento contiguo (`VectorStorage`), métricas de distancia, PRNG determinista (`Pcg64`) y búsqueda exacta (`FlatIndex`).

## Arquitectura actual

```text
src/
├── lib.rs            # API pública del crate
├── distance.rs       # Métricas: L2 al cuadrado, Producto Punto negado y Distancia Coseno
├── storage.rs        # VectorStorage respaldado por un único Vec<f32> plano (localidad de caché)
├── rng.rs            # Generador determinista PCG-XSL-RR-128/64 sin dependencias externas
└── index/
    ├── mod.rs        # Trait VectorIndex y SearchResult
    └── flat.rs       # Índice exacto O(N·d) usado como oráculo (ground truth)
benches/
└── search_bench.rs   # Benchmarks reproducibles con Criterion.rs
```

### Decisiones técnicas

- **Memoria contigua:** Los $N$ vectores de dimensión $d$ se almacenan en un único `Vec<f32>` de longitud $N \cdot d$ y se leen sin copias mediante *slices* (`&[f32]`), evitando *pointer chasing*.
- **Unificación de métricas:** Todas las distancias siguen la convención *"menor = más cercano"*. `L2` omite la raíz cuadrada por monotonicidad y `Dot` niega el producto punto.
- **Reproducibilidad:** Los benchmarks generan los vectores con una implementación propia de `Pcg64` (`SEED = 42`).

## Cómo ejecutar

```bash
# Ejecutar tests unitarios
cargo test

# Ejecutar benchmarks de línea base (Criterion)
cargo bench --bench search_bench
```

## Línea base (Baseline — `FlatIndex`)

Mediciones con `cargo bench --bench search_bench` sobre **10,000 vectores de 384 dimensiones** (~15.36 MB en `f32`), buscando los `TOP_K = 10` vecinos más cercanos:

| Métrica | Latencia central | QPS aprox. | ns / vector | Ancho de banda efectivo | vs. `dot` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`dot`** | `1.8172 ms` | ~550 | ~182 ns | ~8.45 GB/s | base |
| **`l2`** | `1.9476 ms` | ~513 | ~195 ns | ~7.89 GB/s | +7.2% |
| **`cosine`** | `2.4948 ms` | ~401 | ~249 ns | ~6.16 GB/s | +37.3% |

**Objetivo con HNSW:** alcanzar **>90% de Recall@10** frente a `FlatIndex` reduciendo la latencia al menos **10x** (< 0.18–0.25 ms).

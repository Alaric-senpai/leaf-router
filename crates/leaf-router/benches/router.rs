//! Benchmarks for the core routing operations.
//!
//! Run with `cargo bench -p leaf-router`. These measure the operations on
//! the navigation hot path: parsing a location, rendering a location back
//! to a URL, parsing search parameters, and applying a navigation intent.

use criterion::{Criterion, criterion_group, criterion_main};

use leaf_router::{Location, Nav, ParamMap, Route, Router, SearchParams};

/// Minimal route type used to exercise `Router` end to end.
#[derive(Clone, Debug, PartialEq, Eq)]
enum BenchRoute {
    Home,
    User(String),
    Docs(Vec<String>),
    NotFound,
}

impl Route for BenchRoute {
    fn parse(location: &Location) -> Self {
        let segments = location.segments();
        match segments.as_slice() {
            [] => BenchRoute::Home,
            ["users", id] => BenchRoute::User((*id).to_string()),
            [first, rest @ ..] if *first == "docs" => {
                BenchRoute::Docs(rest.iter().map(|s| (*s).to_string()).collect())
            }
            _ => BenchRoute::NotFound,
        }
    }

    fn path(&self) -> String {
        match self {
            BenchRoute::Home => "/".to_string(),
            BenchRoute::User(id) => format!("/users/{id}"),
            BenchRoute::Docs(parts) => format!("/docs/{}", parts.join("/")),
            BenchRoute::NotFound => "/404".to_string(),
        }
    }

    fn not_found() -> Self {
        BenchRoute::NotFound
    }

    fn param_map(&self) -> ParamMap {
        match self {
            BenchRoute::User(id) => {
                ParamMap::from_pairs([("id", leaf_router::ParamValue::One(id.clone()))])
            }
            BenchRoute::Docs(parts) => {
                ParamMap::from_pairs([("rest", leaf_router::ParamValue::Many(parts.clone()))])
            }
            _ => ParamMap::default(),
        }
    }
}

fn bench_location_parse(criterion: &mut Criterion) {
    criterion.bench_function("location_parse", |bencher| {
        bencher.iter(|| {
            let location = Location::parse("/users/42?tab=activity&tab=settings#details")
                .expect("valid location");
            criterion::black_box(location);
        });
    });
}

fn bench_location_to_url_string(criterion: &mut Criterion) {
    let location =
        Location::parse("/docs/a%20path/caf%C3%A9?query=hello%20world").expect("valid location");
    criterion.bench_function("location_to_url_string", |bencher| {
        bencher.iter(|| criterion::black_box(location.to_url_string()));
    });
}

fn bench_search_params_parse(criterion: &mut Criterion) {
    criterion.bench_function("search_params_parse", |bencher| {
        bencher.iter(|| {
            let params = SearchParams::parse("tab=activity&tab=settings&page=2&flag");
            criterion::black_box(params);
        });
    });
}

fn bench_router_apply_push(criterion: &mut Criterion) {
    criterion.bench_function("router_apply_push", |bencher| {
        bencher.iter_batched(
            || Router::<BenchRoute>::from_path("/").expect("valid initial path"),
            |mut router| {
                let mut nav = Nav::new();
                let _ = nav.push_path("/users/42");
                let applied = router.apply_without_guard(&mut nav);
                criterion::black_box((applied, router.route().clone()));
            },
            criterion::BatchSize::SmallInput,
        );
    });
}

criterion_group!(
    benches,
    bench_location_parse,
    bench_location_to_url_string,
    bench_search_params_parse,
    bench_router_apply_push
);
criterion_main!(benches);

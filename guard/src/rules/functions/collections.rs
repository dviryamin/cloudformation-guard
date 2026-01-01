use crate::rules::{
    path_value::{Path, PathAwareValue},
    QueryResult,
};

pub(crate) fn count(args: &[QueryResult]) -> PathAwareValue {
    let count = args
        .iter()
        .filter(|query| !matches!(query, QueryResult::UnResolved(_)))
        .count();

    match args.is_empty() {
        true => PathAwareValue::Int((Path::root(), 0)),
        false => {
            let path = match &args[0] {
                QueryResult::Literal(val) | QueryResult::Resolved(val) => val.self_path().clone(),
                QueryResult::UnResolved(val) => val.traversed_to.self_path().clone(),
            };

            PathAwareValue::Int((path, count as i64))
        }
    }
}

pub(crate) fn keys(args: &[QueryResult]) -> crate::rules::Result<Vec<Option<PathAwareValue>>> {
    let mut results = Vec::new();

    for arg in args {
        match arg {
            QueryResult::Resolved(val) | QueryResult::Literal(val) => {
                match &**val {
                    PathAwareValue::Map((path, map_value)) => {
                        // Return a List containing all the keys
                        let keys_list =
                            PathAwareValue::List((path.clone(), map_value.keys.clone()));
                        results.push(Some(keys_list));
                    }
                    _ => {
                        // For non-map types, return an empty list
                        let path = val.self_path().clone();
                        results.push(Some(PathAwareValue::List((path, vec![]))));
                    }
                }
            }
            QueryResult::UnResolved(_) => {
                results.push(None);
            }
        }
    }

    Ok(results)
}

#[cfg(test)]
#[path = "collections_tests.rs"]
mod collections_tests;

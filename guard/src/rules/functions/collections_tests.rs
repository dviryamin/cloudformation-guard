use super::*;
use crate::rules::eval_context::eval_context_tests::BasicQueryTesting;
use crate::rules::exprs::AccessQuery;
use crate::rules::path_value::*;
use crate::rules::EvalContext;
use pretty_assertions::assert_eq;
use std::convert::TryFrom;
use std::rc::Rc;

#[test]
fn test_count_function() -> crate::rules::Result<()> {
    let value_str = r#"Resources: {}"#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;

    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources"#)?;
    let results = eval.query(&query.query)?;

    match count(&results) {
        PathAwareValue::Int((_, cnt)) => assert_eq!(cnt, 1),
        _ => unreachable!(),
    }

    let value_str = r#"{}"#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;

    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources"#)?;
    let results = eval.query(&query.query)?;

    match count(&results) {
        PathAwareValue::Int((_, cnt)) => assert_eq!(cnt, 0),
        _ => unreachable!(),
    }

    let value_str = r#"
    Resources:
      s3:
        Type: AWS::S3::Bucket
      s32:
        Type: AWS::S3::Bucket
    "#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;
    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources[ Type == 'AWS::S3::Bucket' ]"#)?;
    let results = eval.query(&query.query)?;

    match count(&results) {
        PathAwareValue::Int((_, cnt)) => assert_eq!(cnt, 2),
        _ => unreachable!(),
    }

    let query = AccessQuery::try_from(r#"Resources[ Type == 'AWS::EC2::Instance' ]"#)?;
    let results = eval.query(&query.query)?;

    match count(&results) {
        PathAwareValue::Int((_, cnt)) => assert_eq!(cnt, 0),
        _ => unreachable!(),
    }
    Ok(())
}

#[test]
fn test_keys_function() -> crate::rules::Result<()> {
    // Test with a simple map
    let value_str = r#"
    Resources:
      s3:
        Type: AWS::S3::Bucket
      ec2:
        Type: AWS::EC2::Instance
      rds:
        Type: AWS::RDS::DBInstance
    "#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;
    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources"#)?;
    let results = eval.query(&query.query)?;

    let keys_result = keys(&results)?;
    assert_eq!(keys_result.len(), 1);

    match &keys_result[0] {
        Some(PathAwareValue::List((_, list))) => {
            assert_eq!(list.len(), 3);

            // Check that we have the expected keys
            let key_strings: Vec<String> = list
                .iter()
                .filter_map(|v| {
                    if let PathAwareValue::String((_, s)) = v {
                        Some(s.clone())
                    } else {
                        None
                    }
                })
                .collect();

            assert!(key_strings.contains(&"s3".to_string()));
            assert!(key_strings.contains(&"ec2".to_string()));
            assert!(key_strings.contains(&"rds".to_string()));
        }
        _ => unreachable!("Expected Some(List), got something else"),
    }

    Ok(())
}

#[test]
fn test_keys_function_empty_map() -> crate::rules::Result<()> {
    // Test with an empty map
    let value_str = r#"Resources: {}"#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;
    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources"#)?;
    let results = eval.query(&query.query)?;

    let keys_result = keys(&results)?;
    assert_eq!(keys_result.len(), 1);

    match &keys_result[0] {
        Some(PathAwareValue::List((_, list))) => {
            assert_eq!(list.len(), 0);
        }
        _ => unreachable!("Expected Some(List), got something else"),
    }

    Ok(())
}

#[test]
fn test_keys_function_non_map() -> crate::rules::Result<()> {
    // Test with a non-map value (should return empty list)
    let value_str = r#"
    Resources:
      - item1
      - item2
    "#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;
    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources"#)?;
    let results = eval.query(&query.query)?;

    let keys_result = keys(&results)?;
    assert_eq!(keys_result.len(), 1);

    match &keys_result[0] {
        Some(PathAwareValue::List((_, list))) => {
            assert_eq!(list.len(), 0);
        }
        _ => unreachable!("Expected Some(List), got something else"),
    }

    Ok(())
}

#[test]
fn test_keys_function_nested_map() -> crate::rules::Result<()> {
    // Test with nested maps - get keys of the top-level Properties
    let value_str = r#"
    Resources:
      s3:
        Type: AWS::S3::Bucket
        Properties:
          BucketName: my-bucket
          VersioningConfiguration:
            Status: Enabled
    "#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;
    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources.s3.Properties"#)?;
    let results = eval.query(&query.query)?;

    let keys_result = keys(&results)?;
    assert_eq!(keys_result.len(), 1);

    match &keys_result[0] {
        Some(PathAwareValue::List((_, list))) => {
            assert_eq!(list.len(), 2);

            let key_strings: Vec<String> = list
                .iter()
                .filter_map(|v| {
                    if let PathAwareValue::String((_, s)) = v {
                        Some(s.clone())
                    } else {
                        None
                    }
                })
                .collect();

            assert!(key_strings.contains(&"BucketName".to_string()));
            assert!(key_strings.contains(&"VersioningConfiguration".to_string()));
        }
        _ => unreachable!("Expected Some(List), got something else"),
    }

    Ok(())
}

#[test]
fn test_keys_function_unresolved() -> crate::rules::Result<()> {
    // Test with a query that doesn't resolve
    let value_str = r#"
    Resources:
      s3:
        Type: AWS::S3::Bucket
    "#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;
    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources.ec2"#)?; // ec2 doesn't exist
    let results = eval.query(&query.query)?;

    let keys_result = keys(&results)?;
    assert_eq!(keys_result.len(), 1);

    // Should return None for unresolved queries
    assert!(keys_result[0].is_none());

    Ok(())
}

#[test]
fn test_keys_function_multiple_resources() -> crate::rules::Result<()> {
    // Test with multiple resources being queried at once
    let value_str = r#"
    Resources:
      s3:
        Type: AWS::S3::Bucket
        Properties:
          BucketName: bucket1
          Tags:
            - Key: Name
              Value: MyBucket
      ec2:
        Type: AWS::EC2::Instance
        Properties:
          InstanceType: t2.micro
          ImageId: ami-12345
    "#;
    let value = PathAwareValue::try_from(serde_yaml::from_str::<serde_yaml::Value>(value_str)?)?;
    let mut eval = BasicQueryTesting {
        root: Rc::new(value),
        recorder: None,
    };
    let query = AccessQuery::try_from(r#"Resources.*.Properties"#)?;
    let results = eval.query(&query.query)?;

    let keys_result = keys(&results)?;
    assert_eq!(keys_result.len(), 2);

    // First result (s3 Properties)
    match &keys_result[0] {
        Some(PathAwareValue::List((_, list))) => {
            assert_eq!(list.len(), 2);
            let key_strings: Vec<String> = list
                .iter()
                .filter_map(|v| {
                    if let PathAwareValue::String((_, s)) = v {
                        Some(s.clone())
                    } else {
                        None
                    }
                })
                .collect();
            assert!(key_strings.contains(&"BucketName".to_string()));
            assert!(key_strings.contains(&"Tags".to_string()));
        }
        _ => unreachable!("Expected Some(List) for first result"),
    }

    // Second result (ec2 Properties)
    match &keys_result[1] {
        Some(PathAwareValue::List((_, list))) => {
            assert_eq!(list.len(), 2);
            let key_strings: Vec<String> = list
                .iter()
                .filter_map(|v| {
                    if let PathAwareValue::String((_, s)) = v {
                        Some(s.clone())
                    } else {
                        None
                    }
                })
                .collect();
            assert!(key_strings.contains(&"InstanceType".to_string()));
            assert!(key_strings.contains(&"ImageId".to_string()));
        }
        _ => unreachable!("Expected Some(List) for second result"),
    }

    Ok(())
}

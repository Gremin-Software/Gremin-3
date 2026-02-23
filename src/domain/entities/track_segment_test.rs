use crate::domain::entities::TrackSegment;

#[test]
fn should_create_segment_with_specified_length() {
    let segment = TrackSegment::new(0.0, 50.0);
    assert!((segment.length() - 50.0).abs() < f32::EPSILON);
}

#[test]
fn should_calculate_start_distance_correctly() {
    let segment = TrackSegment::new(100.0, 50.0);
    assert!((segment.start_distance() - 100.0).abs() < f32::EPSILON);
}

#[test]
fn should_calculate_end_distance_correctly() {
    let segment = TrackSegment::new(100.0, 50.0);
    assert!((segment.end_distance() - 150.0).abs() < f32::EPSILON);
}

#[test]
fn should_detect_when_distance_is_within_segment() {
    let segment = TrackSegment::new(100.0, 50.0);
    assert!(segment.contains(125.0));
    assert!(segment.contains(100.0));
    assert!(segment.contains(149.9));
}

#[test]
fn should_detect_when_distance_is_outside_segment() {
    let segment = TrackSegment::new(100.0, 50.0);
    assert!(!segment.contains(50.0));
    assert!(!segment.contains(150.0));
    assert!(!segment.contains(200.0));
}

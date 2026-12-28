//! `glam` in the place of the original's `Vector`, `Matrix` and `Quaternion`: the same
//! names, the same results, and one difference that has to be known.
//!
//! Volume 1, Chapter 2 and Appendix G have the table that this file proves.

use orbiter_core::frames::{attitude, turn};
use orbiter_core::glam::{DMat3, DQuat, DVec3};
use orbiter_golden::{Value, assert_close, cases, number, numbers, section};

const TOLERANCE: f64 = 1e-14;

fn vector(value: &Value) -> DVec3 {
    numbers::<3>(value).into()
}

/// The original stores the rows of a matrix one after the other, `glam` the columns.
fn matrix(value: &Value) -> DMat3 {
    DMat3::from_cols_array(&numbers(value)).transpose()
}

// ANCHOR: quaternion
/// The original's quaternion of a turn is the conjugate of the textbooks' and of `glam`'s.
fn quaternion(value: &Value) -> DQuat {
    DQuat::from_array(numbers(value)).conjugate()
}
// ANCHOR_END: quaternion

#[track_caller]
fn assert_same<const N: usize>(actual: [f64; N], golden: [f64; N], tolerance: f64) {
    let largest = golden.iter().fold(0.0_f64, |max, x| max.max(x.abs()));
    for (actual, golden) in actual.into_iter().zip(golden) {
        assert!(
            (actual - golden).abs() <= tolerance * largest,
            "got {actual:?}, golden {golden:?}, largest {largest:?}",
        );
    }
}

#[track_caller]
fn assert_vector(actual: DVec3, golden: &Value) {
    assert_same(actual.to_array(), numbers::<3>(golden), TOLERANCE);
}

#[track_caller]
fn assert_matrix(actual: DMat3, golden: &Value) {
    let actual = actual.transpose().to_cols_array();
    assert_same(actual, numbers::<9>(golden), TOLERANCE);
}

/// q and -q are the same turn.
#[track_caller]
fn assert_turn(actual: DQuat, golden: &Value, tolerance: f64) {
    let golden = quaternion(golden);
    let sign = actual.dot(golden).signum();
    assert_same((actual * sign).to_array(), golden.to_array(), tolerance);
}

#[test]
fn vectors() {
    for case in cases(&section("math", "vector")) {
        let [a, b] = [vector(&case["a"]), vector(&case["b"])];
        assert_vector(a + b, &case["add"]);
        assert_vector(a - b, &case["sub"]);
        assert_vector(-a, &case["neg"]);
        assert_vector(a * 2.5, &case["mul_s"]);
        assert_vector(a * b, &case["mul_v"]);
        assert_vector(a / 2.5, &case["div_s"]);
        assert_vector(a.cross(b), &case["cross"]);
        assert_vector(a.normalize(), &case["unit"]);
        assert_close(a.dot(b), number(&case["dot"]), TOLERANCE);
        assert_close(a.length(), number(&case["len"]), TOLERANCE);
        assert_close(a.distance(b), number(&case["dist"]), TOLERANCE);
    }
}

#[test]
fn matrices() {
    for case in cases(&section("math", "matrix")) {
        let [a, b] = [matrix(&case["A"]), matrix(&case["B"])];
        let v = vector(&case["v"]);
        assert_matrix(a * b, &case["matmul"]);
        assert_matrix(a * number(&case["s"]), &case["mat_s"]);
        assert_vector(a * v, &case["mulv"]);
        assert_vector(a.transpose() * v, &case["tmulv"]);
        assert_matrix(a.inverse(), &case["inv"]);
        assert_matrix(a.transpose(), &case["transp"]);
        assert_matrix(b * a, &case["premul"]);
        assert_matrix(a * b, &case["postmul"]);
        assert_matrix(b.transpose() * a, &case["tpremul"]);
        assert_matrix(a * b.transpose(), &case["tpostmul"]);
    }
}

#[test]
fn attitudes_from_three_angles() {
    for case in cases(&section("math", "matrix")) {
        let rotation = attitude(vector(&case["rot"]));
        assert_matrix(DMat3::from_quat(rotation), &case["A"]);
        assert_turn(rotation, &case["q_from_R"], TOLERANCE);
        // The same, as three turns: the one on the right comes first.
        let DVec3 { x, y, z } = vector(&case["rot"]);
        let turns = turn(DVec3::X * x) * turn(DVec3::Y * y) * turn(DVec3::Z * z);
        assert_matrix(DMat3::from_quat(turns), &case["A"]);
    }
}

// ANCHOR: quaternions
#[test]
fn quaternions() {
    for case in cases(&section("math", "quaternion")) {
        let [a, b] = [quaternion(&case["qa"]), quaternion(&case["qb"])];
        assert_turn(a * b, &case["qmul"], TOLERANCE);
        assert_turn(b * a, &case["premul"], TOLERANCE);
        assert_turn(a * b, &case["postmul"], TOLERANCE);
        assert_turn(a * b.conjugate(), &case["tpostmul"], TOLERANCE);

        // Near half a turn, the original's way from a matrix to a quaternion divides by a
        // small number, and the result is not quite of length 1. Its formula for a turned
        // vector has the square of that length twice, and cannot be better than that.
        let tolerance = TOLERANCE + 2.0 * (a.length_squared() - 1.0).abs();
        let matrix_a = matrix(&case["RA"]);
        assert_turn(DQuat::from_mat3(&matrix_a), &case["qa"], tolerance);
        let (turn, v) = (a.normalize(), vector(&case["v"]));
        let [there, back] = [&case["mulv"], &case["tmulv"]].map(numbers::<3>);
        assert_same((turn * v).to_array(), there, tolerance);
        assert_same((turn.inverse() * v).to_array(), back, tolerance);
        let rows = DMat3::from_quat(turn).transpose().to_cols_array();
        assert_same(rows, numbers(&case["RA"]), tolerance);
    }
}
// ANCHOR_END: quaternions

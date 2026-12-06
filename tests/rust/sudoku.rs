use super::*;
use chrono::Utc;

fn check_problem_solution(problem: &matrix::Matrix, solution: &matrix::Matrix) -> bool {
    (0..matrix::NUM_OF_CELLS).all(|cell_no| {
        let address = matrix::cell_no_to_addr(cell_no);
        problem[address] == 0 || problem[address] == solution[address]
    }) && solution.check()
}

#[test]
fn solve_test() {
    let x: matrix::Matrix = [
        [0, 0, 4, 0, 5, 0, 0, 0, 1],
        [0, 0, 6, 0, 0, 0, 0, 3, 0],
        [5, 3, 0, 7, 0, 0, 0, 0, 8],
        [1, 2, 0, 0, 6, 0, 0, 8, 0],
        [0, 0, 3, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 9, 0, 0, 7],
        [4, 0, 0, 0, 0, 0, 0, 0, 0],
        [8, 5, 0, 0, 1, 0, 0, 2, 0],
        [0, 0, 0, 6, 0, 0, 1, 0, 0],
    ]
    .into();

    println!("Problem:");
    println!("{}", x);

    let start = Utc::now().time();

    let y = x.solve().unwrap();

    println!("Solution:");
    println!("{}", y);
    let end = Utc::now().time();

    let dt = (end - start).num_microseconds().unwrap() as f64 * 1E-6;
    println!("elapsed time: {:0.6}", dt);

    assert!(check_problem_solution(&x, &y));
    assert!(!x.check());

    {
        let mut y = y.clone();
        y[(5, 2)] = y[(5, 3)];
        assert!(!y.check());
    }

    {
        let mut y = y.clone();
        y[(5, 2)] |= 1;
        assert!(!y.check());
    }

    {
        let mut y = y.clone();
        y[(5, 2)] = 0;
        assert!(!y.check());
    }

    {
        let mut y = y.clone();
        y[(0, 2)] = y[(0, 3)];
        assert!(!check_problem_solution(&x, &y));
    }
}

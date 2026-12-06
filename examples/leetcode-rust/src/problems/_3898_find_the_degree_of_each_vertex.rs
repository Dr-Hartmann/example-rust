pub fn find_degrees(matrix: Vec<Vec<i32>>) -> Vec<i32> {
    // let mut out = vec![];
    // for i in matrix {
    //     let mut res = 0;
    //     for j in i {
    //         res += j;
    //     }
    //     out.push(res);
    // }
    // out

    matrix.iter().map(|inner| inner.iter().sum()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_graph() {
        assert_eq!(
            find_degrees(vec![vec![0, 1, 1], vec![1, 0, 1], vec![1, 1, 0],]),
            vec![2, 2, 2]
        );
    }

    #[test]
    fn isolated_vertex() {
        assert_eq!(
            find_degrees(vec![vec![0, 1, 0], vec![1, 0, 0], vec![0, 0, 0],]),
            vec![1, 1, 0]
        );
    }

    #[test]
    fn single_vertex() {
        assert_eq!(find_degrees(vec![vec![0]]), vec![0]);
    }
}

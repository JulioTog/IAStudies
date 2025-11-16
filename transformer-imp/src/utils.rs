pub fn print_matrix(matrix: Vec<Vec<f32>>){

    let row = matrix.len();
    let col = matrix[0].len();

    for i  in 0..row{
        print!("|");
        for j in 0..col{
            print!(" {} ",matrix[i][j]);
        }
        print!("|");
        println!();
    }
}
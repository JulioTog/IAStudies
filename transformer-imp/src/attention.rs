//implemento funcion para transponer matrices
//luego la voy a utilizar para calcular la transpuesta de la matriz K 
//para el attention.
// pub fn transpose(matrix: &Vec<Vec<f32>>) -> Vec<Vec<f32>> {

//     let row: usize = matrix.len();
//     let col: usize = matrix[0].len();


//     let mut transposed_matrix: Vec<Vec<f32>> = vec![vec![0.0; row]; col];


//         for i in 0..col{
//             for j in 0..row{
//                 transposed_matrix[i][j] = matrix[j][i];
//             }
//         }
//         transposed_matrix
// }


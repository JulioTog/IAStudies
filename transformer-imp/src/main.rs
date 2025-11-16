use std::vec;

mod attention;
mod utils;


fn main() {
   
   //Se utilizan vec ya que al usar arrays
   //no se puede cambiar su tamaño en tiempo de ejecución.
   //lo que me obliga a tener que hardcodear
   //la matriz en el código.
   //lo que para el experimento no es conveniente.

   //Lo mejor es implementar usando Tensores

   //Se define la matriz a transponer.
   let matrix: Vec<Vec<f32>>  = vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]]; 
   let transpose: Vec<Vec<f32>> = attention::transpose(&matrix);
   utils::print_matrix(matrix);
   println!("");
   println!("Transposed Matrix:");
   utils::print_matrix(transpose);

}

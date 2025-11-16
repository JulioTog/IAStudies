use crate::utils::Tensor2D;

mod attention;
mod utils;


fn main() {
   
   const ROWS: usize = 3;
   const COLS: usize = 4;
   //Se define la matriz a transponer.
   let matrix: Tensor2D = Tensor2D::new_rand(ROWS,COLS);
   matrix.print_matrix();
   println!("_____________");

   let transposed_matrix = matrix.transpose();
   transposed_matrix.print_matrix();
   
}

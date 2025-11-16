use crate::utils::Tensor2D;

mod attention;
mod utils;


fn main() {
   
   const ROWS: usize = 3;
   const COLS: usize = 4;
   //Se define la matriz a transponer.
   let matrix: Tensor2D = Tensor2D::new_rand(ROWS,COLS);
   let matrix2: Tensor2D = Tensor2D::new_rand(COLS,2);
   matrix.print_matrix();
   println!("_____________");
   matrix2.print_matrix();
   let matmul_matrix = matrix.matmul(&matrix2);
   println!("_____________");
   matmul_matrix.print_matrix();
   
}

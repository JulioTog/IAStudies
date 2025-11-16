use crate::{attention::scale_dot_product, utils::Tensor2D};

mod attention;
mod utils;


fn main() {
   
   const ROWS: usize = 3;
   const COLS: usize = 4;
   //Se define la matriz a transponer.
   let k: Tensor2D = Tensor2D::new_rand(ROWS,COLS);
   let q: Tensor2D = Tensor2D::new_rand(ROWS,COLS);
   let v: Tensor2D = Tensor2D::new_rand(ROWS,COLS);

   println!("_____K_____");
   k.print_matrix();
   println!("_____Q_____");
   q.print_matrix();

   println!("_____V_____");
   v.print_matrix();

   let result = scale_dot_product(&q, &k, &v);
   println!("_____RESULT_____");
   result.print_matrix();
}
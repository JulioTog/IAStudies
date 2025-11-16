use crate::utils::Tensor2D;


pub fn scale_dot_product(query: &Tensor2D, key: &Tensor2D, values: &Tensor2D) -> Tensor2D {


    //primero calculo el producto punto entre query y key
    let mut dot_product = query.matmul(&key.transpose());
    println!("_____q dot k_____");
    dot_product.print_matrix();
    //obtengo el escalar 
    let scalar = 1.0/(query.get_cols() as f32).sqrt();
    println!(" obtengo scalar: {} ",scalar);
    //multiplico por el escalar y aplico softmax
    dot_product.mul_scalar(scalar);
    println!("_____soft_____");
    dot_product.print_matrix();

    //aplico softmax

    dot_product.softmax();
    dot_product
}

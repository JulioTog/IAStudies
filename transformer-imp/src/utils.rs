
//implementacion de Tensores 2D 
//Porque un Tensor2D y no un vector de vectores?
//porqeu el vector guarda en heap de manera fragmentada (cada fila en un lugar distinto de memoria)
//En cambio generando el struct Tensor2D, se guarda en el heap de manera contigua (todas las filas juntas)

use std::{ f32::NEG_INFINITY};

use crate::attention::scale_dot_product;


pub struct Tensor2D {
 rows: usize,
 cols: usize,
 data: Vec<f32>,
}

impl Tensor2D {
    pub fn new(rows: usize, cols: usize) -> Tensor2D {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],            
        }
    }

    //funcion para generar matrices aleatorias
    //rand::random::<f32>() genera un numero aleatorio entre 0 y 1
    pub fn new_rand(rows: usize, cols: usize) -> Tensor2D {
        
        let data: Vec<f32> = (0..rows*cols).map(|_| rand::random::<f32>()).collect();

        Self {
            rows,
            cols,
            data,            
        }
    }

    pub fn new_from_vec(rows: usize, cols: usize, data: Vec<f32>) -> Tensor2D {

        Self {
            rows,
            cols,
            data,            
            }
        }

    pub fn get(&self, row: usize, col: usize) -> f32 {
        self.data[row * self.cols + col]
        
    }

    pub fn get_cols(&self) -> usize {
        self.cols
        }
    
    pub fn get_rows(&self) -> usize {
        self.cols
        }

    pub fn data_len(&self) -> usize {
        self.data.len()
        }

    pub fn get_data(&self) -> &Vec<f32> {
        &self.data
        }

    //funcion para imprimir la matriz
    //imprime la matriz en formato de tabla

    pub fn print_matrix(&self){
        let lenght = self.rows * self.cols;

        for i  in 0..lenght{
           print!("{} ", self.data[i] );
            if (i+1) % self.cols == 0 {
                println!("");
            }

        }
    }

    //funcion para transponer matrices
    //luego la voy a utilizar para calcular la transpuesta de la matriz K 
    pub fn transpose(&self) -> Tensor2D {

        let mut  transposed_tensor2_d: Tensor2D = Tensor2D::new(self.cols, self.rows);

       for r in 0..self.rows{
        for c in 0..self.cols{
            let index_dest: usize = c * self.rows + r;

            transposed_tensor2_d.data[index_dest] = self.get(r, c)
        }
    }
    return  transposed_tensor2_d;   
}

//funcion de multiplicacion de matrices
pub fn matmul(&self, other: &Tensor2D) -> Tensor2D {

        if self.cols != other.rows {
            panic!("Dimencion incompatibles para la multiplicacion de matrices");
        }
        let mut result = Tensor2D::new(self.rows, other.cols);

        for i in 0..self.rows{
            for j in 0..other.cols{

                for k in 0..self.cols{
                    result.data[i * other.cols + j] += self.get(i,k) * other.get(k,j)
                }
        }
    }
    return result;
}

//multiplicacion de una matriz por un escalar
pub fn mul_scalar(&mut self, scalar: f32){
    for i in 0..self.cols*self.rows{
        self.data[i] = self.data[i] * scalar;
        
    }
}

//Softmax que se aplica por fila
pub fn softmax(&mut self) {
    
    //recorro fila por fila para aplicar el softmax
    //primero obtengo el maximo de la fila para estabilizar la exponencial
    //luego calculo la exponencial de cada elemento y la divido por la suma de las exp

    for r in 0..self.rows{

        //me quedo la fila
        let start = r * self.cols;
        let end = start + self.cols;

        let row_slice = &self.data[start..end];
        let max_val = row_slice.iter().cloned().fold(f32::NEG_INFINITY, f32::max);

        //calculo exp

        let mut sum_exp = 0.0;

        for i in start..end{
            let e = (self.data[i] -max_val).exp();
            self.data[i] = e;
            sum_exp +=  e;
        }

        for i in start..end{

            self.data[i] /= sum_exp;
    }
    }
}
}



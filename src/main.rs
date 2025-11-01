use mathcore::MathCore;

fn main() {
    // 1. Define the expressions you want to integrate as strings.
    let expr_str_1 = "x^2";
    let expr_str_2 = "sin(x)";
    let expr_str_3 = "1 / x";

    // 2. Call the integrate function.
    // The arguments are: (expression, variable_of_integration)

    // Example 1: ∫(x^2) dx
    match MathCore::integrate(expr_str_1, "x") {
        Ok(integral) => {
            // Note: Symbolic integrators typically omit the constant "+ C"
            println!("Integral of {}: {}", expr_str_1, integral);
        }
        Err(e) => {
            println!("Could not integrate {}: {:?}", expr_str_1, e);
        }
    }

    // Example 2: ∫sin(x) dx
    match MathCore::integrate(expr_str_2, "x") {
        Ok(integral) => {
            println!("Integral of {}: {}", expr_str_2, integral);
        }
        Err(e) => {
            println!("Could not integrate {}: {:?}", expr_str_2, e);
        }
    }

    // Example 3: ∫(1/x) dx
    match MathCore::integrate(expr_str_3, "x") {
        Ok(integral) => {
            println!("Integral of {}: {}", expr_str_3, integral);
        }
        Err(e) => {
            println!("Could not integrate {}: {:?}", expr_str_3, e);
        }
    }

    // Example 4: A more complex integral (using the instance)
    // d/dx(x * ln(x)) = ln(x) + 1, so ∫(ln(x)) dx = x*ln(x) - x
    let expr_str_4 = "ln(x)";
    match MathCore::integrate(expr_str_4, "x") {
        Ok(integral) => {
            println!("Integral of {}: {}", expr_str_4, integral);
        }
        Err(e) => {
            println!("Could not integrate {}: {:?}", expr_str_4, e);
        }
    }
}
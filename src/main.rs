// -----------------------------------------------------------
// Motor de Catálogo AVL - Biblioteca Municipal de Santa Ana
// Materia: Estructuras de Datos II
// Josué David Centeno Galicia - CG24004
// -----------------------------------------------------------

// --------------------------------------------
// --- FASE 1: Documentación Técnica ---
//---------------------------------------------

// Box<T>:
//   Es un puntero inteligente que almacena datos en el heap.
//   En un árbol recursivo, los nodos hijos deben tener tamaño conocido en
//   tiempo de compilación. Como Nodo contiene Nodo, eso sería infinito.
//   Box<Nodo> rompe esa recursión: el campo guarda un puntero de tamaño fijo
//   (8 bytes en 64-bit) que apunta al nodo hijo en el heap.
//
// Option<Box<Nodo>>:
//   Envuelve Box<Nodo> en un Option para representar la ausencia de hijo.
//   None = no hay hijo; Some(box_nodo) = existe un hijo.
//
// .as_ref():
//   Convierte &Option<Box<Nodo>> → Option<&Box<Nodo>>.
//   Permite "mirar" el contenido del Option sin mover ni consumir la propiedad
//   (ownership) lo que siempre nos insiste en leer del libro de Rust Inge, también 
//   es la clave clave para el Borrow Checker: prestar (&) en vez de mover.
//
// .take():
//   Extrae el valor de un &mut Option<T>, dejando None en su lugar, y
//   devuelve el valor como Option<T>. En las rotaciones necesitamos mover
//   nodos de un campo a otro; una asignación directa (nodo.campo = otro_campo)
//   violaría el Borrow Checker porque estaríamos moviendo desde un campo
//   mientras el struct está parcialmente prestado. .take() resuelve esto:
//   primero extrae el valor (ownership completo), dejando el campo en None,
//   y luego lo podemos colocar donde queramos sin conflictos de préstamo.

// --- PRUEBA DE ESCRITORIO: inserción de [10, 20, 30, 5, 2, 25] ---
//
// Paso 1 – Insertar 10:
//       10(h=1)
//
// Paso 2 – Insertar 20:
//       10(h=2)
//         \
//         20(h=1)
//
// Paso 3 – Insertar 30:  balance(10) = 0-2 = -2  → ROTACIÓN IZQUIERDA en 10
//   Antes:  10 → 20 → 30   Después:
//         20(h=2)
//        /  \
//      10    30
//
// Paso 4 – Insertar 5:
//         20(h=3)
//        /  \
//      10    30
//      /
//      5
//
// Paso 5 – Insertar 2:  balance(10) = 2-0 = 2  → ROTACIÓN DERECHA en 10
//   Antes: 10→5→2  Después:
//         20(h=3)
//        /  \
//       5    30
//      / \
//     2  10
//
// Paso 6 – Insertar 25:
//         20(h=4)          ← sin desbalance, se inserta directo
//        /  \
//       5    30
//      / \   /
//     2  10 25
//
// Árbol final (visualmente rotado 90°, raíz = 20):
//
//             30
//            /
//           25
//          /
//         20
//        /
//       10
//      /
//      5
//     / \
//    2
//
// Representación correcta en árbol:
//
//          20
//         /  \
//        5    30
//       / \   /
//      2  10 25
//
// Rotaciones ocurridas:
//   1. Rotación Simple Izquierda en nodo 10 (tras insertar 30) → caso derecha-derecha
//   2. Rotación Simple Derecha en nodo 10 (tras insertar 2)    → caso izquierda-izquierda

// -----------------------------------------------------------
//  Estructuras de Datos: Libro, Nodo
// -----------------------------------------------------------

#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

struct Nodo {
    libro: Libro,
    izquierdo: Option<Box<Nodo>>,  // Hijo izquierdo (ISBNs menores)
    derecho: Option<Box<Nodo>>,    // Hijo derecho (ISBNs mayores)
    altura: i32,                   // Altura del subárbol enraizado aquí
}

impl Nodo {
    /// Crea un nodo hoja nuevo con altura 1 (sin hijos).
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// -----------------------------------------------------------
//  Funciones auxiliares de altura y balance
// -----------------------------------------------------------

/// Devuelve la altura de un nodo opcional.
/// .as_ref() evita consumir la propiedad del Option; map_or devuelve 0 si es None.
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

/// Recalcula la altura del nodo como 1 + max(altura_izq, altura_der).
fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

/// Factor de balance = altura_izq - altura_der.
/// > 1 → pesado a la izquierda; < -1 → pesado a la derecha.
fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

// -----------------------------------------------------------
//  Rotaciones 
// -----------------------------------------------------------

/// Rotación simple a la derecha (caso izquierda-izquierda).
///
///   Por qué? .take() y no asignación directa:
///   Rust no permite mover un campo de un struct mientras ese struct esté
///   prestado (incluso parcialmente). Si escribiéramos `y.izquierdo = x.derecho`
///   directamente, el compilador detectaría que `x` fue movido desde `y.izquierdo`
///   y al mismo tiempo intentamos acceder a `x.derecho` dentro de `y`. .take()
///   extrae el valor dejando None en el campo original, satisfaciendo al
///   Borrow Checker: el campo queda en un estado válido (None) antes de que
///   hagamos cualquier otra operación con el valor extraído.

fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    // Extraemos el hijo izquierdo de y (queda None en y.izquierdo)
    let mut x = y.izquierdo.take().expect("Hijo izquierdo ausente");
    // El subárbol derecho de x pasa a ser el hijo izquierdo de y
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    // y pasa a ser hijo derecho de x
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x  // x es la nueva raíz del subárbol
}

/// Rotación simple a la izquierda (caso derecha-derecha).
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    // Extraemos el hijo derecho de x
    let mut y = x.derecho.take().expect("Hijo derecho ausente");
    // El subárbol izquierdo de y pasa a ser el hijo derecho de x
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    // x pasa a ser hijo izquierdo de y
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y  // y es la nueva raíz del subárbol
}

// -----------------------------------------------------------
//  Inserción con auto-balanceo
// -----------------------------------------------------------

/// Inserta un libro en el subárbol y devuelve la nueva raíz balanceada.
/// Consume nodo_opt mediante .take() para evitar aliasing ilegal.
fn insertar(nodo_opt: Option<Box<Nodo>>, libro: Libro) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)),  // Árbol vacío: nuevo nodo hoja
        Some(n) => n,
    };

    let isbn_nuevo = libro.isbn;

    if isbn_nuevo < nodo.libro.isbn {
        // Insertar en subárbol izquierdo; .take() libera ownership del campo
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), libro));
    } else if isbn_nuevo > nodo.libro.isbn {
        // Insertar en subárbol derecho
        nodo.derecho = Some(insertar(nodo.derecho.take(), libro));
    } else {
        // ISBN duplicado: no se inserta
        return nodo;
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Caso Izquierda-Izquierda → rotación simple derecha
    if balance > 1 && isbn_nuevo < nodo.izquierdo.as_ref().unwrap().libro.isbn {
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Derecha → rotación simple izquierda
    if balance < -1 && isbn_nuevo > nodo.derecho.as_ref().unwrap().libro.isbn {
        return rotar_izquierda(nodo);
    }
    // Caso Izquierda-Derecha → rotación doble: izquierda en hijo, derecha en raíz
    if balance > 1 && isbn_nuevo > nodo.izquierdo.as_ref().unwrap().libro.isbn {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Izquierda → rotación doble: derecha en hijo, izquierda en raíz
    if balance < -1 && isbn_nuevo < nodo.derecho.as_ref().unwrap().libro.isbn {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }

    nodo
}

// -----------------------------------------------------------
//  FASE 2: Motor de Consulta : Búsqueda eficiente (sin copias)
// -----------------------------------------------------------

/// Busca un libro por ISBN y devuelve una referencia (&Libro) sin copiar datos.
/// Uso de referencias:
///   - El parámetro es &Option<Box<Nodo>>: préstamo inmutable del árbol.
///   - El retorno Option<&Libro> enlaza su lifetime al préstamo de entrada,
///     garantizando que la referencia es válida mientras el árbol exista.
///   - No se usa .clone() en ningún momento: cero copias de datos.

fn buscar<'a>(nodo: &'a Option<Box<Nodo>>, isbn: u32) -> Option<&'a Libro> {
    // Extraemos referencia al Box interno; si es None retornamos None
    let n = nodo.as_ref()?;

    if isbn == n.libro.isbn {
        // Encontrado: devolvemos referencia al libro dentro del nodo
        Some(&n.libro)
    } else if isbn < n.libro.isbn {
        // ISBN buscado es menor → buscar en subárbol izquierdo
        buscar(&n.izquierdo, isbn)
    } else {
        // ISBN buscado es mayor → buscar en subárbol derecho
        buscar(&n.derecho, isbn)
    }
}

// -----------------------------------------------------------
//  FASE 3: Eliminación con re-balanceo
// -----------------------------------------------------------

/// Encuentra y devuelve una referencia al nodo con el ISBN mínimo del subárbol.
/// Usado para hallar el sucesor in-orden (mínimo del subárbol derecho).
fn encontrar_minimo(nodo: &Box<Nodo>) -> &Libro {
    match &nodo.izquierdo {
        None => &nodo.libro,           // Sin hijo izquierdo: este es el mínimo
        Some(izq) => encontrar_minimo(izq),
    }
}

/// Elimina el nodo con ISBN mínimo del subárbol y retorna la nueva raíz.
fn eliminar_minimo(mut nodo: Box<Nodo>) -> Option<Box<Nodo>> {
    if nodo.izquierdo.is_none() {
        // Este nodo es el mínimo; su hijo derecho (si existe) lo reemplaza
        return nodo.derecho.take();
    }
    // Eliminar recursivamente en el subárbol izquierdo
    nodo.izquierdo = eliminar_minimo(nodo.izquierdo.take().unwrap());
    actualizar_altura(&mut nodo);
    Some(balancear(nodo))
}

/// Aplica las rotaciones necesarias para mantener la propiedad AVL.
/// Se llama después de cualquier modificación estructural (inserción o eliminación).
fn balancear(mut nodo: Box<Nodo>) -> Box<Nodo> {
    let balance = obtener_balance(&nodo);

    // Pesado a la izquierda
    if balance > 1 {
        // Verificar si el hijo izquierdo está pesado a la derecha (caso Izq-Der)
        if obtener_balance(nodo.izquierdo.as_ref().unwrap()) < 0 {
            let hijo_izq = nodo.izquierdo.take().unwrap();
            nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        }
        return rotar_derecha(nodo);
    }

    // Pesado a la derecha
    if balance < -1 {
        // Verificar si el hijo derecho está pesado a la izquierda (caso Der-Izq)
        if obtener_balance(nodo.derecho.as_ref().unwrap()) > 0 {
            let hijo_der = nodo.derecho.take().unwrap();
            nodo.derecho = Some(rotar_derecha(hijo_der));
        }
        return rotar_izquierda(nodo);
    }

    nodo  // Ya balanceado
}

/// Elimina el nodo con el ISBN dado y retorna la nueva raíz del subárbol.
///
/// Casos manejados:
///   1. Nodo hoja (sin hijos) -> simplemente se elimina (retorna None).
///   2. Nodo con un solo hijo -> ese hijo lo reemplaza.
///   3. Nodo con dos hijos    -> se reemplaza con el sucesor in-orden
///                               (mínimo del subárbol derecho), se elimina
///                                dicho sucesor del subárbol derecho, y se
///                                re-balancea.
/// Tras cada eliminación se actualizan altura y balance (rotaciones si necesario).
fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {
    // Si el árbol/subárbol está vacío, no hay nada que eliminar
    let mut nodo = nodo_opt?;

    if isbn < nodo.libro.isbn {
        // El ISBN a eliminar está en el subárbol izquierdo
        nodo.izquierdo = eliminar(nodo.izquierdo.take(), isbn);
    } else if isbn > nodo.libro.isbn {
        // El ISBN a eliminar está en el subárbol derecho
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    } else {
        // --- Nodo encontrado: aplicar uno de los tres casos ---

        match (nodo.izquierdo.take(), nodo.derecho.take()) {
            // Caso 1: Nodo hoja → eliminar directamente
            (None, None) => return None,

            // Caso 2a: Solo hijo derecho → el hijo derecho reemplaza al nodo
            (None, Some(der)) => return Some(der),

            // Caso 2b: Solo hijo izquierdo → el hijo izquierdo reemplaza al nodo
            (Some(izq), None) => return Some(izq),

            // Caso 3: Dos hijos → usar sucesor in-orden
            (Some(izq), Some(der)) => {
                // Encontrar el sucesor: mínimo del subárbol derecho
                let sucesor_libro = encontrar_minimo(&der).clone();
                // Eliminar el sucesor del subárbol derecho
                let nuevo_der = eliminar_minimo(der);
                // Reemplazar el libro del nodo actual con el del sucesor
                nodo.libro = sucesor_libro;
                // Restaurar hijos
                nodo.izquierdo = Some(izq);
                nodo.derecho = nuevo_der;
            }
        }
    }

    // Actualizar altura y re-balancear antes de retornar
    actualizar_altura(&mut nodo);
    Some(balancear(nodo))
}

// -----------------------------------------------------------
//  FASE 4 (OPCIÓN B): Estadísticas del árbol
// -----------------------------------------------------------

/// Contiene las estadísticas generales del árbol AVL.
struct Estadisticas<'a> {
    altura_total: i32,
    total_nodos: usize,
    libro_isbn_mayor: Option<&'a Libro>,
}

/// Calcula recursivamente: altura total, número de nodos y libro con ISBN mayor.
///
/// El ISBN mayor siempre estará en el nodo más a la derecha del árbol BST.
fn calcular_estadisticas<'a>(nodo: &'a Option<Box<Nodo>>) -> Estadisticas<'a> {
    match nodo.as_ref() {
        None => Estadisticas {
            altura_total: 0,
            total_nodos: 0,
            libro_isbn_mayor: None,
        },
        Some(n) => {
            // Estadísticas de subárbol izquierdo y derecho
            let est_izq = calcular_estadisticas(&n.izquierdo);
            let est_der = calcular_estadisticas(&n.derecho);

            // El ISBN mayor está en el extremo derecho del árbol
            let isbn_mayor = est_der.libro_isbn_mayor.unwrap_or(&n.libro);

            Estadisticas {
                altura_total: n.altura,
                total_nodos: 1 + est_izq.total_nodos + est_der.total_nodos,
                libro_isbn_mayor: Some(isbn_mayor),
            }
        }
    }
}

// -----------------------------------------------------------
//  Impresión del árbol (función base proporcionada)
// -----------------------------------------------------------

/// Imprime el árbol rotado 90° (derecho arriba, izquierdo abajo).
/// El nivel controla la indentación → representa la profundidad visualmente.
fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo {
        imprimir(&n.derecho, nivel + 1);
        println!("{:indent$}[ISBN: {}] {}", "", n.libro.isbn, n.libro.titulo, indent = nivel * 4);
        imprimir(&n.izquierdo, nivel + 1);
    }
}

// -----------------------------------------------------------
//  Pruebas Completas
// -----------------------------------------------------------

fn main() {
    //Construcción del árbol
    let mut raiz: Option<Box<Nodo>> = None;

    let datos = vec![
        (10, "El Quijote"),
        (20, "1984"),
        (30, "Hamlet"),
        (5,  "Fahrenheit 451"),
        (2,  "La Odisea"),
        (25, "El Principito"),
    ];

    println!(" \n----------------------------------------------");
    println!("   Sistema de Inventario de Librería (AVL)     ");
    println!(" ----------------------------------------------\n");

    for (isbn, titulo) in datos {
        let libro = Libro { isbn, titulo: titulo.to_string() };
        raiz = Some(insertar(raiz.take(), libro));
    }

    println!("─── Árbol inicial (vista rotada 90°, raíz ≈ centro) ───");
    imprimir(&raiz, 0);

    //FASE 2: Pruebas de búsqueda
    println!("\n─── FASE 2: Búsqueda por ISBN ───────────────────────");

    // Caso 1: libro existente
    match buscar(&raiz, 20) {
        Some(libro) => println!("Encontrado ISBN 20 → \"{}\"", libro.titulo),
        None        => println!("ISBN 20 no encontrado"),
    }

    // Caso 2: libro inexistente
    match buscar(&raiz, 99) {
        Some(libro) => println!("Encontrado ISBN 99 → \"{}\"", libro.titulo),
        None        => println!("ISBN 99 no existe en el catálogo (comportamiento correcto)"),
    }

    // Caso borde: árbol vacío
    let arbol_vacio: Option<Box<Nodo>> = None;
    match buscar(&arbol_vacio, 10) {
        Some(_) => println!("Encontró algo en árbol vacío (error)"),
        None    => println!("Búsqueda en árbol vacío → None (comportamiento correcto)"),
    }

    //FASE 3: Pruebas de eliminación
    println!("\n─── FASE 3: Eliminación con re-balanceo ─────────────");

    // Caso 1: Eliminar nodo hoja (ISBN 2)
    println!("\n[1] Eliminando nodo hoja ISBN=2 (La Odisea)...");
    raiz = eliminar(raiz.take(), 2);
    imprimir(&raiz, 0);

    // Caso 2: Eliminar nodo con un hijo (ISBN 25)
    println!("\n[2] Eliminando nodo con un hijo ISBN=25 (El Principito)...");
    raiz = eliminar(raiz.take(), 25);
    imprimir(&raiz, 0);

    // Caso 3: Eliminar nodo con dos hijos (ISBN 20 - raíz)
    println!("\n[3] Eliminando nodo con dos hijos ISBN=20 (1984)...");
    raiz = eliminar(raiz.take(), 20);
    imprimir(&raiz, 0);

    // Caso borde: eliminar ISBN inexistente (debe no hacer nada)
    println!("\n[4] Intentando eliminar ISBN=99 (inexistente)...");
    raiz = eliminar(raiz.take(), 99);
    println!("    → Árbol sin cambios (comportamiento correcto)");
    imprimir(&raiz, 0);

    // FASE 4 (opción b): Estadísticas 
    println!("\n─── FASE 4 (Opción B): Estadísticas del árbol ───────");

    // Reconstruimos el árbol completo para las estadísticas
    let mut raiz2: Option<Box<Nodo>> = None;
    let datos2 = vec![
        (10, "El Quijote"), (20, "1984"), (30, "Hamlet"),
        (5,  "Fahrenheit 451"), (2,  "La Odisea"), (25, "El Principito"),
    ];
    for (isbn, titulo) in datos2 {
        let libro = Libro { isbn, titulo: titulo.to_string() };
        raiz2 = Some(insertar(raiz2.take(), libro));
    }

    let stats = calcular_estadisticas(&raiz2);
    println!("  Altura total del árbol : {}", stats.altura_total);
    println!("  Total de nodos         : {}", stats.total_nodos);
    match stats.libro_isbn_mayor {
        Some(l) => println!("  Libro con ISBN mayor   : ISBN={} → \"{}\"", l.isbn, l.titulo),
        None    => println!("  Árbol vacío"),
    }

    println!("\n----------------------------------------------------");
    println!("  Todas las pruebas completadas exitosamente.");
    println!("------------------------------------------------------");
}



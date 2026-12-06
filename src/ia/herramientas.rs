use super::*;

pub(super) fn tiene_capacitor(netlist: &str) -> bool {
    netlist.lines().any(|l| l.trim_start().to_ascii_uppercase().starts_with('C'))
}

pub fn herramientas(netlist: &str, con_snapshots: bool) -> Value {
    let mut lista = herramientas_base();
    if let Some(v) = lista.as_array_mut()
        && con_snapshots
    {
        v.push(json!({
            "type": "function",
            "function": {
                "name": "comparar_con_snapshot",
                "description": "Compara el circuito actual con uno guardado antes: qué valores y piezas cambiaron, y cómo cambiaron los voltajes y corrientes. Sin argumentos regresa la lista de los que hay.",
                "parameters": {
                    "type": "object",
                    "properties": { "snapshot": { "type": "string", "description": "Número o nombre, por ejemplo 1" } }
                }
            }
        }));
    }
    if let Some(v) = lista.as_array_mut() {
        if !tiene_capacitor(netlist) {
            v.retain(|h| h["function"]["name"] != "calcular_rc_pasa_bajos");
            return lista;
        }
        v.insert(
            0,
            json!({
                "type": "function",
                "function": {
                    "name": "ajustar_pasa_bajos",
                    "description": "Cambia la resistencia del filtro RC pasa bajos para que corte en la frecuencia pedida. Calcula y aplica el cambio en un solo paso.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "frecuencia_hz": { "type": "number", "description": "Frecuencia de corte en Hz" }
                        },
                        "required": ["frecuencia_hz"]
                    }
                }
            }),
        );
    }
    lista
}

pub(super) fn herramientas_base() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "calcular_rc_pasa_bajos",
                "description": "Calcula la resistencia de un filtro RC pasa bajos para una frecuencia de corte, conservando el capacitor del circuito.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "frecuencia_hz": { "type": "number", "description": "Frecuencia de corte en Hz" }
                    },
                    "required": ["frecuencia_hz"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "cambiar_valor",
                "description": "Cambia el valor de un componente de la netlist.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "componente": { "type": "string", "description": "Nombre del componente, por ejemplo R1" },
                        "valor": { "type": "string", "description": "Valor en notación SPICE, por ejemplo 3.18k o 100n" }
                    },
                    "required": ["componente", "valor"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "evitar_que_se_queme",
                "description": "Busca con el simulador el valor que debe tener un componente para que otro no se queme, y lo aplica. Sirve para LED, diodos y resistencias.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "cambiar": { "type": "string", "description": "Componente al que se le cambia el valor, por ejemplo R1, D2 o V1" },
                        "proteger": { "type": "string", "description": "Componente que no se debe quemar, por ejemplo D1" }
                    },
                    "required": ["cambiar", "proteger"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "ajustar_valor",
                "description": "Busca con el simulador el valor exacto que debe tener un componente para que una medida llegue a un objetivo, y lo aplica. Ejemplos: que por el LED D1 pasen 15 mA (componente D2 o R1, medida I(D1), objetivo 15m). Que el nodo n2 tenga 5 V (medida V(n2), objetivo 5).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "componente": { "type": "string", "description": "Componente que se va a cambiar, por ejemplo R1 o D2" },
                        "medida": { "type": "string", "description": "Qué se mide: I(nombre) para corriente o V(nodo) para voltaje" },
                        "objetivo": { "type": "string", "description": "Valor que debe tener la medida, por ejemplo 15m o 5" }
                    },
                    "required": ["componente", "medida", "objetivo"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "agregar_componente",
                "description": "Agrega un componente nuevo al circuito y lo conecta. Di en paralelo a qué componente va, o entre qué dos nodos del mapa.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "tipo": { "type": "string", "enum": ["resistencia", "capacitor", "inductor", "led", "diodo", "zener", "fuente"] },
                        "valor": { "type": "string", "description": "Valor en notación SPICE, por ejemplo 1k, 100n o 5. Para un LED, su color: rojo, verde, azul, amarillo, naranja o blanco. Para un zener, su voltaje" },
                        "en_paralelo_a": { "type": "string", "description": "Componente al que va en paralelo, por ejemplo R3" },
                        "nodo_a": { "type": "string", "description": "Si no va en paralelo, primer nodo. Para LED y diodos es el ánodo" },
                        "nodo_b": { "type": "string", "description": "Si no va en paralelo, segundo nodo. Para LED y diodos es el cátodo" }
                    },
                    "required": ["tipo"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "cambiar_dominio",
                "description": "Cambia cómo se ve el circuito en el lienzo: en el tiempo, en s (Laplace, con H(s), polos y ceros) o en fasores a una frecuencia. En fasores regresa el voltaje de cada nodo como magnitud y ángulo.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "dominio": { "type": "string", "enum": ["tiempo", "s", "fasores"] },
                        "frecuencia_hz": { "type": "number", "description": "Solo para fasores, por ejemplo 1000" }
                    },
                    "required": ["dominio"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "punto_de_operacion",
                "description": "Simula el circuito en DC y devuelve el voltaje de cada nodo y la corriente de cada componente.",
                "parameters": { "type": "object", "properties": {} }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "revisar_limites",
                "description": "Revisa si algún componente se quema: corriente de los LED y potencia de las resistencias contra su límite.",
                "parameters": { "type": "object", "properties": {} }
            }
        }
    ])
}

pub fn formato(v: f64) -> String {
    if v.abs() < 1e-12 {
        return "0".into();
    }
    let (escala, sufijo) = [
        (1e6, "meg"),
        (1e3, "k"),
        (1.0, ""),
        (1e-3, "m"),
        (1e-6, "u"),
        (1e-9, "n"),
        (1e-12, "p"),
    ]
    .into_iter()
    .find(|(e, _)| v.abs() >= *e * 0.9995)
    .unwrap_or((1e-12, "p"));
    let n = v / escala;
    let decimales = if n.abs() < 10.0 {
        2
    } else if n.abs() < 100.0 {
        1
    } else {
        0
    };
    let texto = format!("{n:.decimales$}");
    let texto = if texto.contains('.') {
        texto.trim_end_matches('0').trim_end_matches('.')
    } else {
        &texto
    };
    format!("{texto}{sufijo}")
}

pub(super) fn numero(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(spice::valor))
}

pub fn calcular_rc(netlist: &str, frecuencia: f64) -> Result<String, String> {
    if frecuencia.is_nan() || frecuencia <= 0.0 {
        return Err("la frecuencia debe ser mayor que cero".into());
    }
    let c = netlist
        .lines()
        .find_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            (p.len() >= 4 && p[0].to_ascii_lowercase().starts_with('c'))
                .then(|| spice::valor(p[3]))
                .flatten()
        })
        .ok_or("el circuito no tiene capacitor, así que no es un filtro RC")?;
    let r = 1.0 / (2.0 * PI * frecuencia * c);
    Ok(json!({ "r": formato(r), "c": formato(c) }).to_string())
}

pub fn ajustar_pasa_bajos(netlist: &str, frecuencia: f64) -> Result<(String, String), String> {
    let calculo: Value =
        serde_json::from_str(&calcular_rc(netlist, frecuencia)?).map_err(|e| e.to_string())?;
    let r = calculo["r"].as_str().unwrap_or_default();
    let nombre = netlist
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .find(|n| n.to_ascii_lowercase().starts_with('r') && cambiable(n))
        .ok_or("el circuito no tiene resistencia")?;
    let nueva = cambiar_valor(netlist, nombre, r)?;
    Ok((
        nueva,
        format!(
            "{nombre} ahora vale {r} (capacitor {})",
            calculo["c"].as_str().unwrap_or("?")
        ),
    ))
}

pub fn cambiar_valor(netlist: &str, nombre: &str, valor: &str) -> Result<String, String> {
    let valor = valor.trim().trim_end_matches(['V', 'v']).trim();
    spice::valor(valor).ok_or(format!("«{valor}» no es un valor válido"))?;
    let mut resultado = Err(format!("no existe el componente {nombre}"));
    let lineas: Vec<String> = netlist
        .lines()
        .map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 4 || !p[0].eq_ignore_ascii_case(nombre) {
                return l.to_string();
            }
            let nuevo = if p[3].starts_with("DZ") {
                format!("DZ{}", valor.replace('.', "_"))
            } else if spice::valor(p[3]).is_some() && cambiable(p[0]) {
                valor.to_string()
            } else {
                resultado = Err(format!("{nombre} no tiene un valor que se pueda cambiar"));
                return l.to_string();
            };
            resultado = Ok(());
            let mut p: Vec<String> = p.iter().map(|s| s.to_string()).collect();
            p[3] = nuevo;
            p.join(" ")
        })
        .collect();
    resultado
        .map(|_| lineas.join("\n"))
        .map_err(|e| format!("{e}. Usa un componente que en el mapa tenga se_puede_cambiar en true"))
}

pub fn cambiable(nombre: &str) -> bool {
    let n = nombre.to_ascii_uppercase();
    !["RSW", "RV", "Q", "B", "VAM", "RLP", "RF", "RK", "RT", "LT", "S", "K"].iter().any(|x| n.starts_with(x))
}

pub(super) fn resolver(netlist: &str, nombre: &str) -> String {
    let lineas: Vec<Vec<&str>> = netlist.lines().map(|l| l.split_whitespace().collect()).collect();
    if lineas.iter().any(|p| p.first().is_some_and(|n| n.eq_ignore_ascii_case(nombre))) {
        return nombre.to_string();
    }
    let usan: Vec<&str> = lineas
        .iter()
        .filter(|p| p.len() >= 4 && p[3].eq_ignore_ascii_case(nombre))
        .map(|p| p[0])
        .collect();
    match usan[..] {
        [unico] => unico.to_string(),
        _ => nombre.to_string(),
    }
}

pub(super) fn valor_actual(netlist: &str, nombre: &str) -> Option<f64> {
    if !cambiable(nombre) {
        return None;
    }
    netlist.lines().find_map(|l| {
        let p: Vec<&str> = l.split_whitespace().collect();
        (p.len() >= 4 && p[0].eq_ignore_ascii_case(nombre))
            .then(|| spice::valor(&p[3].trim_start_matches("DZ").replace('_', ".")))
            .flatten()
    })
}

pub(super) fn medir(netlist: &str, medida: &str) -> Result<f64, String> {
    let op = spice::operacion(netlist)?;
    let m = medida.trim();
    let (lista, nombre) = match m.get(..2).map(|x| x.to_ascii_uppercase()) {
        Some(x) if x == "I(" => (&op.corrientes, &m[2..]),
        Some(x) if x == "V(" => (&op.voltajes, &m[2..]),
        _ => return Err(format!("«{medida}» no es una medida: usa I(nombre) o V(nodo)")),
    };
    let nombre = nombre.trim_end_matches(')');
    lista
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(nombre))
        .map(|(_, v)| if m.starts_with(['I', 'i']) { v.abs() } else { *v })
        .ok_or(format!("no encuentro {medida} en el circuito"))
}

pub(super) fn texto_de(netlist: &str, nombre: &str, v: f64) -> String {
    let zener = netlist.lines().any(|l| {
        let p: Vec<&str> = l.split_whitespace().collect();
        p.len() >= 4 && p[0].eq_ignore_ascii_case(nombre) && p[3].starts_with("DZ")
    });
    let (escala, sufijo) = if zener {
        (1.0, "")
    } else {
        [(1e6, "meg"), (1e3, "k"), (1.0, ""), (1e-3, "m"), (1e-6, "u"), (1e-9, "n")]
            .into_iter()
            .find(|(e, _)| v.abs() >= *e)
            .unwrap_or((1e-12, "p"))
    };
    let n = format!("{:.5}", v / escala);
    format!("{}{sufijo}", n.trim_end_matches('0').trim_end_matches('.'))
}

pub fn ajustar_valor(netlist: &str, nombre: &str, medida: &str, objetivo: f64) -> Result<(String, String), String> {
    let inicial = valor_actual(netlist, nombre).ok_or(format!(
        "{nombre} no tiene un valor que se pueda cambiar. Usa un componente que en el mapa tenga se_puede_cambiar en true"
    ))?;
    let prueba = |v: f64| -> Result<f64, String> { medir(&cambiar_valor(netlist, nombre, &texto_de(netlist, nombre, v))?, medida) };
    prueba(inicial)?;
    let puntos: Vec<f64> = (0..=48).map(|k| inicial * 10f64.powf(-3.0 + k as f64 / 8.0)).collect();
    let mut anterior: Option<(f64, f64)> = None;
    let mut mejor = (inicial, f64::INFINITY);
    let mut tramo = None;
    for &v in &puntos {
        let Ok(m) = prueba(v) else { continue };
        let error = m - objetivo;
        if error.abs() < mejor.1 {
            mejor = (v, error.abs());
        }
        if let Some((va, ea)) = anterior
            && ea.signum() != error.signum()
        {
            tramo = Some((va, v, ea));
            break;
        }
        anterior = Some((v, error));
    }
    let valor = match tramo {
        Some((mut a, mut b, ea)) => {
            for _ in 0..30 {
                let medio = (a * b).sqrt();
                let em = prueba(medio)? - objetivo;
                if em.signum() == ea.signum() { a = medio } else { b = medio }
            }
            (a * b).sqrt()
        }
        None => {
            let logrado = prueba(mejor.0)?;
            return Err(format!(
                "ningún valor de {nombre} entre {} y {} logra {medida} = {}. Lo más cerca es {} con {medida} = {}",
                texto_de(netlist, nombre, puntos[0]), texto_de(netlist, nombre, puntos[48]), formato(objetivo),
                texto_de(netlist, nombre, mejor.0), formato(logrado)
            ));
        }
    };
    let texto = texto_de(netlist, nombre, valor);
    let nueva = cambiar_valor(netlist, nombre, &texto)?;
    let logrado = medir(&nueva, medida)?;
    Ok((nueva, format!("{nombre} ahora vale {texto} y con eso {medida} = {}", formato(logrado))))
}

pub fn evitar_que_se_queme(netlist: &str, cambiar: &str, proteger: &str) -> Result<(String, String), String> {
    let modelo = |n: &str| {
        netlist
            .lines()
            .map(|l| l.split_whitespace().collect::<Vec<_>>())
            .find(|p| p.len() >= 4 && p[0].eq_ignore_ascii_case(n))
            .map(|p| p[3].to_ascii_uppercase())
    };
    let tiene_limite = |n: &str| {
        let m = modelo(n).unwrap_or_default();
        m.starts_with("LED") || m.starts_with("DIODO") || n.to_ascii_uppercase().starts_with('R')
    };
    if !tiene_limite(proteger) && tiene_limite(cambiar) && valor_actual(netlist, proteger).is_some() && valor_actual(netlist, cambiar).is_none() {
        return evitar_que_se_queme(netlist, proteger, cambiar);
    }
    let linea: Vec<&str> = netlist
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .find(|p| p.len() >= 4 && p[0].eq_ignore_ascii_case(proteger))
        .ok_or(format!("no existe el componente {proteger}"))?;
    let objetivo = match (linea[0].chars().next().map(|c| c.to_ascii_uppercase()), linea[3].to_ascii_uppercase()) {
        (Some('D'), m) if m.starts_with("LED") => spice::LIMITE_LED * 0.75,
        (Some('D'), m) if m == "DIODO" => spice::LIMITE_DIODO * 0.75,
        (Some('D'), m) if m == "DIODO_1N4007" => spice::LIMITE_1N4007 * 0.75,
        (Some('R'), _) => {
            let r = spice::valor(linea[3]).ok_or("la resistencia no tiene valor")?;
            (spice::aguante_de(netlist, linea[0]).unwrap_or(spice::LIMITE_RESISTENCIA) * 0.75 / r).sqrt()
        }
        _ => return Err(format!("{proteger} no tiene un límite que revisar. Sirve para LED, diodos y resistencias")),
    };
    let actual = medir(netlist, &format!("I({})", linea[0]))?;
    if actual <= objetivo {
        return Err(format!("{proteger} no se quema: lleva {}A y aguanta hasta {}A", formato(actual), formato(objetivo / 0.75)));
    }
    let quemados = |red: &str| -> Vec<String> {
        spice::revisar(red)
            .map(|v| v.into_iter().filter(|r| r.se_quema).map(|r| r.componente).collect())
            .unwrap_or_default()
    };
    let mut meta = objetivo;
    for _ in 0..12 {
        let (nueva, texto) = ajustar_valor(netlist, cambiar, &format!("I({})", linea[0]), meta)?;
        let siguen = quemados(&nueva);
        if !siguen.iter().any(|q| q.eq_ignore_ascii_case(cambiar) || q.eq_ignore_ascii_case(proteger)) {
            return Ok((nueva, texto));
        }
        meta *= 0.85;
    }
    Err(format!("no encontré un valor de {cambiar} con el que ni {cambiar} ni {proteger} se quemen"))
}

pub fn punto_de_operacion(netlist: &str) -> Result<String, String> {
    let op = spice::operacion(netlist)?;
    let voltajes: serde_json::Map<String, Value> = op
        .voltajes
        .iter()
        .map(|(n, v)| (n.clone(), json!(format!("{}V", formato(*v)))))
        .collect();
    let corrientes: serde_json::Map<String, Value> = op
        .corrientes
        .iter()
        .map(|(n, i)| (n.clone(), json!(format!("{}A", formato(i.abs())))))
        .collect();
    Ok(json!({ "voltajes": voltajes, "corrientes": corrientes }).to_string())
}

pub fn revisar_limites(netlist: &str) -> Result<String, String> {
    let revisiones: Vec<Value> = spice::revisar(netlist)?
        .into_iter()
        .map(|r| {
            json!({
                "componente": r.componente,
                "medida": r.medida,
                "limite": r.limite,
                "se_quema": r.se_quema
            })
        })
        .collect();
    Ok(Value::Array(revisiones).to_string())
}

pub(super) fn agregar_componente(netlist: &str, args: &Value) -> Result<(String, String), String> {
    let texto = |k: &str| args[k].as_str().map(str::trim).filter(|x| !x.is_empty()).map(String::from).or_else(|| args[k].as_f64().map(formato));
    let tipo = texto("tipo").unwrap_or_default().to_lowercase();
    let valor = texto("valor");
    let (a, b) = match texto("en_paralelo_a") {
        Some(otro) => {
            let otro = resolver(netlist, &otro);
            netlist
                .lines()
                .map(|l| l.split_whitespace().collect::<Vec<_>>())
                .find(|p| p.len() >= 3 && p[0].eq_ignore_ascii_case(&otro))
                .map(|p| (p[1].to_string(), p[2].to_string()))
                .ok_or(format!("no encuentro {otro} en el circuito"))?
        }
        None => {
            let nodo = |k: &str| texto(k).map(|n| if n.eq_ignore_ascii_case("tierra") || n == "gnd" { "0".to_string() } else { n }).ok_or(format!("falta en_paralelo_a o {k}"));
            (nodo("nodo_a")?, nodo("nodo_b")?)
        }
    };
    let existe = |n: &str| netlist.lines().any(|l| l.split_whitespace().skip(1).take(2).any(|x| x == n));
    if !existe(&a) || !existe(&b) {
        return Err(format!("los nodos {a} y {b} tienen que existir en el mapa"));
    }
    let (letra, modelo) = match tipo.as_str() {
        "resistencia" => ("R", valor.clone().unwrap_or("1k".into())),
        "capacitor" => ("C", valor.clone().unwrap_or("100n".into())),
        "inductor" => ("L", valor.clone().unwrap_or("10m".into())),
        "fuente" => ("V", valor.clone().unwrap_or("5".into())),
        "diodo" => ("D", "DIODO".into()),
        "zener" => ("D", format!("DZ{}", valor.clone().unwrap_or("5.1".into()).trim_end_matches(['V', 'v']).replace('.', "_"))),
        "led" => {
            let color = valor.clone().map(|c| c.to_lowercase()).filter(|c| crate::circuito::COLORES_LED.iter().any(|(n, ..)| n == c)).unwrap_or("rojo".into());
            ("D", format!("LED_{}", color.to_uppercase()))
        }
        otro => return Err(format!("no sé agregar «{otro}». Puedo resistencia, capacitor, inductor, led, diodo, zener o fuente")),
    };
    let usado = |n: &str| netlist.lines().any(|l| l.split_whitespace().next().is_some_and(|x| x.eq_ignore_ascii_case(n)));
    let nombre = (1..).map(|k| format!("{letra}{k}")).find(|n| !usado(n)).unwrap_or_default();
    let linea = format!("{nombre} {a} {b} {modelo}");
    let nueva = format!("{}\n{linea}\n", netlist.trim_end());
    let que = if tipo == "led" { "LED".to_string() } else { tipo };
    Ok((nueva, format!("agregué {nombre} ({que}) entre {a} y {b}")))
}

pub fn usar_herramienta(actual: &mut String, dominio: &mut Option<(String, f64)>, snapshots: &[(String, String)], nombre: &str, args: &Value) -> String {
    let antes = actual.clone();
    let resultado = match nombre {
        "ajustar_pasa_bajos" => numero(&args["frecuencia_hz"])
            .ok_or("falta frecuencia_hz".to_string())
            .and_then(|f| ajustar_pasa_bajos(&*actual, f))
            .map(|(nueva, texto)| {
                *actual = nueva;
                texto
            }),
        "calcular_rc_pasa_bajos" => numero(&args["frecuencia_hz"])
            .ok_or("falta frecuencia_hz".to_string())
            .and_then(|f| calcular_rc(&*actual, f)),
        "cambiar_valor" => {
            let valor = args["valor"]
                .as_str()
                .and_then(|v| v.split_whitespace().next())
                .map(|v| v.trim_end_matches(['Ω', 'F', 'H', 'V']).to_string())
                .or_else(|| args["valor"].as_f64().map(formato))
                .unwrap_or_default();
            cambiar_valor(&*actual, &resolver(&*actual, args["componente"].as_str().unwrap_or("")), &valor).map(
                |nueva| {
                    *actual = nueva;
                    "listo".to_string()
                },
            )
        }
        "evitar_que_se_queme" => evitar_que_se_queme(
            &*actual,
            &resolver(&*actual, args["cambiar"].as_str().unwrap_or("")),
            &resolver(&*actual, args["proteger"].as_str().unwrap_or("")),
        )
        .map(|(nueva, texto)| {
            *actual = nueva;
            texto
        }),
        "ajustar_valor" => numero(&args["objetivo"])
            .ok_or("falta objetivo".to_string())
            .and_then(|o| {
                ajustar_valor(
                    &*actual,
                    &resolver(&*actual, args["componente"].as_str().unwrap_or("")),
                    args["medida"].as_str().unwrap_or(""),
                    o,
                )
            })
            .map(|(nueva, texto)| {
                *actual = nueva;
                texto
            }),
        "agregar_componente" => agregar_componente(&*actual, args).map(|(nueva, texto)| {
            *actual = nueva;
            texto
        }),
        "punto_de_operacion" => punto_de_operacion(&*actual),
        "revisar_limites" => revisar_limites(&*actual),
        "cambiar_dominio" => cambiar_dominio(&*actual, args).map(|(d, f, texto)| {
            *dominio = Some((d, f));
            texto
        }),
        "comparar_con_snapshot" => comparar_con_snapshot(&*actual, snapshots, args["snapshot"].as_str().map(String::from).or_else(|| args["snapshot"].as_f64().map(|n| format!("{n}"))).unwrap_or_default().trim()),
        otro => Err(format!("no existe la herramienta {otro}")),
    };
    let mut texto = resultado.unwrap_or_else(|e| format!("error: {e}"));
    if *actual != antes
        && let Ok(revision) = spice::revisar(&*actual)
    {
        let quemados: Vec<String> = revision.iter().filter(|r| r.se_quema).map(|r| format!("{} ({} y aguanta {})", r.componente, r.medida, r.limite)).collect();
        if !quemados.is_empty() {
            texto.push_str(&format!(". Ojo, con este cambio se quema: {}", quemados.join(", ")));
        }
    }
    texto
}

pub fn comparar_con_snapshot(netlist: &str, snapshots: &[(String, String)], cual: &str) -> Result<String, String> {
    let lista = || snapshots.iter().enumerate().map(|(k, (n, _))| format!("{}: {n}", k + 1)).collect::<Vec<_>>().join("\n");
    let elegido = cual
        .parse::<usize>()
        .ok()
        .and_then(|k| snapshots.get(k.wrapping_sub(1)))
        .or_else(|| snapshots.iter().find(|(n, _)| !cual.is_empty() && n.to_lowercase().contains(&cual.to_lowercase())));
    let Some((nombre, viejo)) = elegido else {
        return if snapshots.is_empty() { Err("no hay snapshots".into()) } else { Ok(format!("Estos son los que hay:\n{}", lista())) };
    };
    let lineas = |t: &str| -> Vec<(String, String)> {
        t.lines()
            .filter_map(|l| l.split_once(char::is_whitespace).map(|(n, r)| (n.to_string(), r.split_whitespace().collect::<Vec<_>>().join(" "))))
            .collect()
    };
    let (antes, ahora) = (lineas(viejo), lineas(netlist));
    let mut cambios = Vec::new();
    for (n, r) in &ahora {
        match antes.iter().find(|(m, _)| m == n) {
            None => cambios.push(format!("{n} es nueva: {r}")),
            Some((_, v)) if v != r => cambios.push(format!("{n} cambió de «{v}» a «{r}»")),
            _ => {}
        }
    }
    for (n, v) in &antes {
        if !ahora.iter().any(|(m, _)| m == n) {
            cambios.push(format!("{n} ya no está: {v}"));
        }
    }
    let mut medidas = Vec::new();
    if let (Ok(a), Ok(b)) = (spice::operacion(viejo), spice::operacion(netlist)) {
        let mut comparar = |va: &[(String, f64)], vb: &[(String, f64)], unidad: &str, prefijo: &str| {
            for (n, x) in vb {
                if let Some((_, y)) = va.iter().find(|(m, _)| m == n)
                    && (x - y).abs() > 1e-9_f64.max(1e-3 * y.abs())
                {
                    medidas.push(format!("{prefijo}({n}): {}{unidad} → {}{unidad}", formato(y.abs()), formato(x.abs())));
                }
            }
        };
        comparar(&a.voltajes, &b.voltajes, "V", "V");
        comparar(&a.corrientes, &b.corrientes, "A", "I");
    }
    let quemados = |t: &str| -> Vec<String> {
        spice::revisar(t).map(|v| v.into_iter().filter(|r| r.se_quema).map(|r| r.componente).collect()).unwrap_or_default()
    };
    Ok(json!({
        "comparado_con": nombre,
        "cambios_en_el_circuito": if cambios.is_empty() { vec!["ninguno".to_string()] } else { cambios },
        "medidas_que_cambiaron": medidas,
        "se_quemaban_antes": quemados(viejo),
        "se_queman_ahora": quemados(netlist),
    })
    .to_string())
}

pub(super) fn cambiar_dominio(netlist: &str, args: &Value) -> Result<(String, f64, String), String> {
    let pedido = args["dominio"].as_str().unwrap_or("").trim().to_lowercase();
    let d = match pedido.as_str() {
        "tiempo" | "t" => "tiempo",
        "s" | "laplace" | "frecuencia compleja" => "s",
        "fasores" | "fasor" | "jw" | "jω" => "fasores",
        otro => return Err(format!("no conozco el dominio «{otro}». Usa tiempo, s o fasores")),
    };
    let f = numero(&args["frecuencia_hz"]).unwrap_or(0.0);
    let texto = match d {
        "fasores" => {
            let usada = if f > 0.0 { f } else { 1000.0 };
            let lista = crate::circuito::dominio::fasores_de_texto(netlist, usada)
                .map(|v| v.iter().map(|(n, m, g)| format!("V({n}) = {}", crate::circuito::dominio::polar(*m, *g))).collect::<Vec<_>>().join(", "))
                .unwrap_or_default();
            format!("el lienzo ya está en fasores a {}Hz. {lista}", formato(usada))
        }
        "s" => "el lienzo ya está en s. H(s), polos y ceros se ven en la pestaña Fórmulas".to_string(),
        _ => "el lienzo regresó al dominio del tiempo".to_string(),
    };
    Ok((d.to_string(), f, texto))
}

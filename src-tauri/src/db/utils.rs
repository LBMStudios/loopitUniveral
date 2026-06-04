use chrono::{Datelike, NaiveDate};

/// Retorna la fecha de hoy en formato YYYY-MM-DD.
pub fn hoy() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Suma `months` meses a una fecha NaiveDate con clamping al último día del mes.
/// Replica exactamente la lógica de `addMonths` del backend Node.js.
pub fn add_months(date: NaiveDate, months: u32) -> NaiveDate {
    let year = date.year();
    let month = date.month(); // 1-based

    let total_months = (year as u32) * 12 + month - 1 + months;
    let new_year = (total_months / 12) as i32;
    let new_month = (total_months % 12) + 1; // 1-based

    // Calcular el último día del mes destino
    let max_day = days_in_month(new_year, new_month);
    let clamped_day = date.day().min(max_day);

    NaiveDate::from_ymd_opt(new_year, new_month, clamped_day)
        .expect("fecha calculada inválida")
}

/// Convierte una NaiveDate a formato AnioMes "YYYY-MM".
pub fn to_anio_mes(date: NaiveDate) -> String {
    format!("{:04}-{:02}", date.year(), date.month())
}

/// Parsea una cadena "YYYY-MM-DD" a NaiveDate.
pub fn parse_date(s: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|_| format!("Formato de fecha inválido '{}' (esperado YYYY-MM-DD)", s))
}

/// Redondea un f64 a 2 decimales (aritmética monetaria).
pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Detecta si un error de rusqlite es una violación de constraint UNIQUE.
/// SQLITE_CONSTRAINT_UNIQUE tiene extended_code = 2067 (0x811).
pub fn es_violacion_unicidad(e: &rusqlite::Error) -> bool {
    matches!(
        e,
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error { extended_code: 2067, .. },
            _
        )
    )
}

fn days_in_month(year: i32, month: u32) -> u32 {
    // El primer día del mes siguiente menos un día = último día del mes actual
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .unwrap()
        .pred_opt()
        .unwrap()
        .day()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_months_normal() {
        let d = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        assert_eq!(add_months(d, 3), NaiveDate::from_ymd_opt(2024, 4, 15).unwrap());
    }

    #[test]
    fn add_months_year_rollover() {
        let d = NaiveDate::from_ymd_opt(2024, 11, 1).unwrap();
        assert_eq!(add_months(d, 3), NaiveDate::from_ymd_opt(2025, 2, 1).unwrap());
    }

    #[test]
    fn add_months_clamps_to_last_day() {
        // 31 de enero + 1 mes = 28/29 de febrero (clamp)
        let d = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        assert_eq!(add_months(d, 1), NaiveDate::from_ymd_opt(2024, 2, 29).unwrap()); // 2024 bisiesto
        let d2 = NaiveDate::from_ymd_opt(2023, 1, 31).unwrap();
        assert_eq!(add_months(d2, 1), NaiveDate::from_ymd_opt(2023, 2, 28).unwrap());
    }

    #[test]
    fn round2_precision() {
        assert_eq!(round2(1.005), 1.01);
        assert_eq!(round2(10.0 / 3.0), 3.33);
    }
}

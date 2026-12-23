use crate::severity::Severity;

pub struct Diagnostic {
    pub severity: Severity,
    pub code: Option<DiagnosticCode>,
    
}

pub struct DiagnosticCode {}

-- Document types enum
CREATE TYPE document_type AS ENUM (
    'lab_report',
    'imaging',
    'prescription',
    'discharge_summary',
    'medical_history',
    'vaccination_record',
    'allergy_report',
    'pathology_report',
    'other'
);

-- Health reports/medical documents table
CREATE TABLE IF NOT EXISTS health_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    patient_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    doctor_id UUID NOT NULL REFERENCES users(id) ON DELETE SET NULL,
    appointment_id UUID REFERENCES appointments(id) ON DELETE SET NULL,
    document_type document_type NOT NULL,
    title VARCHAR(255) NOT NULL,
    description TEXT,
    file_url VARCHAR(500) NOT NULL,
    file_size INT,
    file_name VARCHAR(255),
    mime_type VARCHAR(100),
    is_private BOOLEAN NOT NULL DEFAULT FALSE,
    is_archived BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_health_documents_patient_id ON health_documents(patient_id);
CREATE INDEX IF NOT EXISTS idx_health_documents_doctor_id ON health_documents(doctor_id);
CREATE INDEX IF NOT EXISTS idx_health_documents_appointment_id ON health_documents(appointment_id);
CREATE INDEX IF NOT EXISTS idx_health_documents_document_type ON health_documents(document_type);
CREATE INDEX IF NOT EXISTS idx_health_documents_created_at ON health_documents(created_at);
CREATE INDEX IF NOT EXISTS idx_health_documents_is_archived ON health_documents(is_archived);

-- Medical conditions table
CREATE TABLE IF NOT EXISTS medical_conditions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    patient_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    condition_name VARCHAR(255) NOT NULL,
    description TEXT,
    diagnosis_date DATE,
    status VARCHAR(50),
    severity VARCHAR(50),
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_medical_conditions_patient_id ON medical_conditions(patient_id);
CREATE INDEX IF NOT EXISTS idx_medical_conditions_status ON medical_conditions(status);

-- Allergies table
CREATE TABLE IF NOT EXISTS patient_allergies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    patient_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    allergen VARCHAR(255) NOT NULL,
    reaction VARCHAR(255),
    severity VARCHAR(50),
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_patient_allergies_patient_id ON patient_allergies(patient_id);

-- Vaccination records table
CREATE TABLE IF NOT EXISTS vaccination_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    patient_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    vaccine_name VARCHAR(255) NOT NULL,
    vaccination_date DATE NOT NULL,
    expiry_date DATE,
    provider VARCHAR(255),
    batch_number VARCHAR(100),
    certificate_url VARCHAR(500),
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_vaccination_records_patient_id ON vaccination_records(patient_id);
CREATE INDEX IF NOT EXISTS idx_vaccination_records_vaccine_name ON vaccination_records(vaccine_name);

-- Medical history/summary table
CREATE TABLE IF NOT EXISTS medical_summaries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    patient_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    summary TEXT NOT NULL,
    last_updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    UNIQUE(patient_id)
);

CREATE INDEX IF NOT EXISTS idx_medical_summaries_patient_id ON medical_summaries(patient_id);

-- Document sharing (who can access documents)
CREATE TABLE IF NOT EXISTS document_sharing (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id UUID NOT NULL REFERENCES health_documents(id) ON DELETE CASCADE,
    shared_with_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    permission_level VARCHAR(50),
    shared_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ,

    UNIQUE(document_id, shared_with_user_id)
);

CREATE INDEX IF NOT EXISTS idx_document_sharing_document_id ON document_sharing(document_id);
CREATE INDEX IF NOT EXISTS idx_document_sharing_shared_with_user_id ON document_sharing(shared_with_user_id);

-- Document audit log (who accessed what)
CREATE TABLE IF NOT EXISTS document_access_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id UUID NOT NULL REFERENCES health_documents(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE SET NULL,
    action VARCHAR(50),
    access_timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_document_access_logs_document_id ON document_access_logs(document_id);
CREATE INDEX IF NOT EXISTS idx_document_access_logs_user_id ON document_access_logs(user_id);
CREATE INDEX IF NOT EXISTS idx_document_access_logs_access_timestamp ON document_access_logs(access_timestamp);

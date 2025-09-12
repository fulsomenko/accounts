import type { Database } from '../Database/Database.js';
import { DeviceRow } from './DeviceRepository.js';
import type { Repository } from './Repository.js';
interface Diagnostics {
  hw: string;
  fw: string;
  sw: string;
  status: boolean;
  checksum: string;
  loggedAt?: Date;
}

export interface DiagnosticsRow {
  id: string;
  device_id: string;
  hw: string;
  fw: string;
  sw: string;
  status: boolean;
  checksum: string;
  logged_at: Date;
}

export class DiagnosticsRepository implements Repository<DiagnosticsRow, DeviceRow> {
  constructor(private db: Database) {}

  async insert(diagnostics: Diagnostics, id: { id: string }): Promise<string> {
    const result = await this.db.query<{ id: string }>(
      'INSERT INTO diagnostics (device_id, hw, fw, sw, status, checksum, logged_at) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id',
      [id, diagnostics.hw, diagnostics.fw, diagnostics.sw, diagnostics.status, diagnostics.checksum, diagnostics.loggedAt || new Date()]
    );
    return result[0].id;
  }

  async get({ 
    relation 
  }: { 
    relation: DeviceRow['id'][]
  }): Promise<DiagnosticsRow[]> {
    const result = await this.db.query<DiagnosticsRow>(
      'SELECT * FROM diagnostics WHERE device_id = ANY($1)',
      relation
    );

    return result;
  }
}

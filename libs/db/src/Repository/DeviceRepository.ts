import type { Database } from '../Database/Database.js';
import type { Repository } from './Repository.js';

export interface DeviceRow {
  id: string;
  host: string;
  created_at: Date;
}

export class DeviceRepository implements Repository<DeviceRow> {
  constructor(private db: Database) {}

  async insert({ host }: Partial<DeviceRow>): Promise<string> {
    const result = await this.db.query<{ id: string }>(
      'INSERT INTO devices (host) VALUES ($1) RETURNING id',
      [host]
    );
    return result[0].id;
  }

  async get({ select: id }: { select: DeviceRow['id'][] }): Promise<DeviceRow[]> {
    const result = await this.db.query<DeviceRow>(
      'SELECT * FROM devices WHERE id = ANY($1)',
      [id]
    );

    return result;
  }
}


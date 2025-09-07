import { Database } from './Database/index.js';

export * from './Database/index.js';
export * from './Repository/index.js';

/** Function to test db connection. Uses `process.env` */
export async function testDb() {
  const host = process.env.PGHOST 
  const port = Number.parseInt(process.env.PGPORT!)
  const user = process.env.PGUSER
  const password = process.env.PGPASSWORD
  const database = process.env.PGDATABASE 
  
  const db = new Database({ host, port, database, user, password, });
  
  await db.init();

  return db;
}


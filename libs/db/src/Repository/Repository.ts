export interface Repository<T extends { id: string }, R = unknown> {
  insert(entity: (T | Partial<T>), relation?: Partial<R>): Promise<string>;
  get(options: { select?: T['id'][], relation?: string[] }): Promise<T[]>;
}


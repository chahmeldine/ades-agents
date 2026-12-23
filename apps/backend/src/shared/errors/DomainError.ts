export class DomainError extends Error {
  constructor(readonly code: 'NOT_FOUND' | 'INVALID', message: string) {
    super(message);
  }
}

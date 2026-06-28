/**
 * Represents a custom error type for Valorant API operations.
 * Extends the native `Error` class and allows attaching additional data of type `T`.
 *
 * @typeParam T - The type of additional data to attach to the error.
 *
 * @property data - Additional data associated with the error.
 *
 * @constructor
 * Creates a new `ValError` instance.
 * @param data - An object containing error details and additional data.
 *
 * @method parse
 * Parses a standard `Error` object into a `ValError` instance.
 * @param error - The error to parse.
 * @returns A new `ValError` instance with the error's details.
 */
export class ValError<T = any> extends Error {
	public readonly data: T;

	public constructor(data: ValError) {
		super(data.message);
		this.data = data.data;
	}

	public static parse<T>(error: Error): ValError<T> {
		return new ValError({
			name: error.name,
			message: error.message,
			stack: error.stack,
			data: undefined,
		});
	}
}

import * as z from 'zod';

export const User = z.object({
	id: z.number(),
	handle: z.string(),
	display_name: z.string(),
	pfp: z.nullable(z.string())
});
export type User = z.infer<typeof User>;

export const Channel = z.object({
	id: z.number(),
	name: z.string(),
	space: z.number()
});
export type Channel = z.infer<typeof Channel>;

export const Space = z.object({
	id: z.number(),
	name: z.string(),
	channels: z.array(Channel)
});
export type Space = z.infer<typeof Space>;

export const Message = z.object({
	id: z.number(),
	content: z.string(),
	author: z.number(),
	channel: z.number(),
	attachments: z.array(z.string())
});
export type Message = z.infer<typeof Message>;

export const Attachment = z.object({
	hash: z.string(),
	ordering: z.number(),
	message: z.number()
});
export type Attachment = z.infer<typeof Attachment>;

export const LoginCredentials = z.object({
	email: z.string(),
	password: z.string()
});
export type LoginCredentials = z.infer<typeof LoginCredentials>;

export const LoginResponse = z.object({
	token: z.string(),
	profile: User
});
export type LoginResponse = z.infer<typeof LoginResponse>;

export const UserAuth = z.object({
	email: z.email(),
	password: z.string()
});
export type UserAuth = z.infer<typeof UserAuth>;

export const UserCreate = z.object({
	email: z.string(),
	password: z.string(),
	handle: z.string()
});
export type UserCreate = z.infer<typeof UserCreate>;

export const UserUpdate = z.object({
	pfp: z.nullable(z.string()),
	handle: z.string(),
	display_name: z.string()
});
export type UserUpdate = z.infer<typeof UserUpdate>;

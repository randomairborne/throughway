import { LoginResponse, User, UserUpdate, type UserAuth, type UserCreate } from './model';

export class Client {
	token: string;
	profile: User;
	constructor(token: string, user: User) {
		this.token = token;
		this.profile = user;
	}
	static async withToken(token: string): Promise<Client> {
		const profile = await User.parseAsync(await request('GET', '/user/self', token, {}));
		return new Client(token, profile);
	}
	cachedProfile(): User {
		return this.profile;
	}
	async fetchProfile(): Promise<User> {
		this.profile = await User.parseAsync(await this.request('GET', '/user/self', {}));
		return this.profile;
	}
	async updateProfile(update: UserUpdate): Promise<User> {
		this.profile = await User.parseAsync(await this.request('PUT', '/user/self', update));
		return this.profile;
	}
	async request(
		method: 'GET' | 'PUT' | 'POST' | 'PATCH' | 'DELETE',
		path: string | URL,
		object: Object
	): Promise<Object> {
		return await request(method, path, this.token, object);
	}
}

export async function login(login: UserAuth): Promise<Client> {
	const out = await LoginResponse.parseAsync(await request('POST', '/login', '', login));
	return new Client(out.token, out.profile);
}

export async function create_user(create: UserCreate): Promise<Client> {
	const out = await LoginResponse.parseAsync(await request('POST', '/user/self', '', create));
	return new Client(out.token, out.profile);
}

export async function request(
	method: 'GET' | 'PUT' | 'POST' | 'PATCH' | 'DELETE',
	path: string | URL,
	token: string,
	object: Object
): Promise<Object> {
	const resp = await fetch(`/api${path}`, {
		method: method,
		body: method === 'GET' ? undefined : JSON.stringify(object),
		headers: {
			'Content-Type': 'application/json',
			Authorization: token
		}
	});
	if (!resp.ok) {
		throw new Error(await resp.text());
	}
	return await resp.json();
}

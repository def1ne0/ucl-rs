import * as path from 'path';
import { ExtensionContext } from 'vscode';
import {
	LanguageClient,
	LanguageClientOptions,
	ServerOptions,
	TransportKind
} from 'vscode-languageclient/node';

let client: LanguageClient;

export function activate(context: ExtensionContext) {
	const serverExecutable =
		"/home/define/Documents/rust_projects/unified_config_linter/target/release/ucl-lsp";

	const serverOptions: ServerOptions = {
		run: { command: serverExecutable, transport: TransportKind.stdio },
		debug: { command: serverExecutable, transport: TransportKind.stdio }
	};

	const clientOptions: LanguageClientOptions = {
		// Указываем, для каких файлов работает линтер
		documentSelector: [
			{ scheme: 'file', language: 'dotenv' },
			{ scheme: 'file', pattern: '**/.env*' }
		]
	};

	client = new LanguageClient(
		'envLinter',
		'Env Linter',
		serverOptions,
		clientOptions
	);

	client.start();
}

export function deactivate(): Thenable<void> | undefined {
	if (!client) {
		return undefined;
	}
	return client.stop();
}

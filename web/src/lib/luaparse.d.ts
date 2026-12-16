declare module 'luaparse' {
  export function parse(source: string, options?: { luaVersion?: '5.1' | '5.2' | '5.3' | 'LuaJIT'; comments?: boolean }): unknown
}

export function isOpen(socket: WebSocket) {
  return socket.readyState === WebSocket.OPEN;
}

export function sendTo(socket: WebSocket, message: string | Uint8Array) {
  if (!isOpen(socket)) return false;
  try {
    socket.send(message);
    return true;
  } catch {
    return false;
  }
}

export function answerTheClose(socket: WebSocket) {
  if (socket.readyState !== WebSocket.CLOSED) socket.close(1000);
}

export function acceptedWith(socket: WebSocket) {
  return new Response(null, { status: 101, webSocket: socket });
}

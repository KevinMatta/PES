"""`greet`: build a greeting."""


def greet(name: str, *, shout: bool = False) -> str:
    message = f"Hello, {name.strip()}!"
    return message.upper() if shout else message

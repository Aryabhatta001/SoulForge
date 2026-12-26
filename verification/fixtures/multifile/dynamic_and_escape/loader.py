import importlib
from .. import outside


def load_plugin(name):
    return importlib.import_module(name)

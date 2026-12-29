import yaml

from configcrunch import InvalidDocumentError
from configcrunch_tests.acceptance.testcases import ConfigcrunchTestCase
from configcrunch_tests.fixtures.documents import Base


class YamlLoading(ConfigcrunchTestCase):
    @classmethod
    def fixture_name(cls):
        return 'yaml_loading'

    def test_value_types(self):
        doc = Base.from_yaml(self.fix_get_path('value_types.yml'))
        expected_result = self.fix_get_yml('value_types.yml')

        self.assertEqual(yaml.dump(expected_result), yaml.dump(doc.to_dict()))

    def test_error_position_int_key(self):
        self.assertErrorPosition('int_key.yml', 6, 7)

    def test_error_position_unquoted_variable(self):
        self.assertErrorPosition('unquoted_variable.yml', 3, 15)

    def test_error_position_in_list(self):
        self.assertErrorPosition('in_list.yml', 6, 14)

    def assertErrorPosition(self, path, line, column):
        with self.assertRaisesRegex(InvalidDocumentError, f'line: {line}, column: {column}\\)'):
            Base.from_yaml(self.fix_get_path(path))

Feature: Show a fixture
  People who may read a project see each of its fixtures with its values and links.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the public project "Rocket"
    And Alice created the private project "Shuttle"
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string"
    And the project "Rocket" has the domain entity "Order" with the properties "total: integer" and the associations "customer: one Customer as orders: many"
    And the domain entity "Customer" has the fixture "Ada" with the values "email = ada@example.com"
    And the domain entity "Order" has the fixture "First order" with the values "total = 3" and the links "customer = Ada"
    And the project "Shuttle" has the domain entity "Planet" with the properties "name: string"
    And the domain entity "Planet" has the fixture "Mars" with the values "name = Mars"

  Scenario: Showing a fixture
    Given I am signed in as Alice
    When I want to show a fixture with:
      | fixture | First order |
    Then the answer contains:
      | name                                          | First order |
      | entity                                        | Order       |
      | property values' property                     | total       |
      | property values' integer value                | 3           |
      | association values' association               | customer    |
      | association values' association' target name  | orders      |
      | association values' association' target entity | Customer   |
      | association values' target fixture            | Ada         |
      | association values' target fixture' entity    | Customer    |

  Scenario: Anyone may read the fixtures of a public project
    Given I am not signed in
    When I want to show a fixture with:
      | fixture | Ada |
    Then the answer contains:
      | name | Ada |

  Scenario: People who may not read the project
    Given I am signed in as Bob
    When I want to show a fixture with:
      | fixture | Mars |
    Then it fails because I am not allowed to read the project
